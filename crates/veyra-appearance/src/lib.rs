//! Shared Veyra GTK appearance and per-user settings integration.
//!
//! Every Veyra GTK application reads the same typed settings file, applies the
//! selected theme/accent tokens, and watches the configuration directory so a
//! change from Settings is reflected in running shell applications.

use gtk::gdk::Display;
use gtk::gio;
use gtk::prelude::*;
use gtk::{Application, CssProvider, Settings};
use std::cell::RefCell;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
pub use veyra_settings_core::{AccentColor, ClockFormat, DesktopSettings, DockDensity, ThemeMode};

const SETTINGS_FILE: &str = "settings.toml";

/// Return the user's Veyra configuration directory.
pub fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"))
        .join("veyra")
}

/// Return the per-user settings path.
pub fn settings_path() -> PathBuf {
    config_dir().join(SETTINGS_FILE)
}

/// Load validated settings; missing, malformed or unsupported values fall back
/// to the conservative defaults.
pub fn load_settings() -> DesktopSettings {
    fs::read_to_string(settings_path())
        .ok()
        .and_then(|contents| toml::from_str(&contents).ok())
        .unwrap_or_default()
}

/// Save settings atomically so a running shell never observes a partial TOML
/// document. The settings contain preferences only, not credentials.
pub fn save_settings(settings: &DesktopSettings) -> io::Result<()> {
    let path = settings_path();
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid settings path"))?;
    fs::create_dir_all(parent)?;

    let contents = toml::to_string_pretty(settings)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let temporary = parent.join(format!(".settings.toml.tmp-{}", std::process::id()));
    let write_result = (|| {
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&temporary)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, &path)
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    write_result
}

/// Keep an appearance monitor alive until the GTK application shuts down.
/// The optional callback receives new settings after an atomic save or rename.
pub fn watch_settings(application: &Application, on_change: impl Fn(DesktopSettings) + 'static) {
    if let Some(monitor) = install_appearance_monitor(on_change) {
        let monitor = Rc::new(RefCell::new(Some(monitor)));
        application.connect_shutdown(move |_| drop(monitor.borrow_mut().take()));
    }
}

/// Format the panel clock with an explicitly selected or locale-default format.
pub fn format_clock(now: &gtk::glib::DateTime, format: ClockFormat) -> Option<String> {
    let pattern = match format {
        ClockFormat::Local => "%a  %d %b  %X",
        ClockFormat::TwentyFourHour => "%a  %d %b  %H:%M",
        ClockFormat::TwelveHour => "%a  %d %b  %I:%M %p",
    };
    now.format(pattern)
        .ok()
        .map(|formatted| formatted.to_string())
}

/// Start a low-frequency background sampler for sysfs/procfs and short system
/// commands. GTK widgets receive snapshots through the supplied channel.
pub fn spawn_status_monitor<T, F>(
    sender: mpsc::Sender<T>,
    mut sample: F,
) -> io::Result<thread::JoinHandle<()>>
where
    T: Send + 'static,
    F: FnMut() -> T + Send + 'static,
{
    thread::Builder::new()
        .name("veyra-status-monitor".to_owned())
        .spawn(move || loop {
            if sender.send(sample()).is_err() {
                break;
            }
            thread::sleep(Duration::from_secs(5));
        })
}

struct AppearanceMonitor {
    _monitor: gio::FileMonitor,
}

fn install_appearance_monitor(
    on_change: impl Fn(DesktopSettings) + 'static,
) -> Option<AppearanceMonitor> {
    let display = Display::default()?;
    let provider = CssProvider::new();
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let gtk_settings = Settings::default();
    let (system_theme_name, system_prefers_dark) = gtk_settings
        .as_ref()
        .map(|settings| {
            (
                settings
                    .gtk_theme_name()
                    .map(|theme_name| theme_name.to_string())
                    .unwrap_or_default(),
                settings.is_gtk_application_prefer_dark_theme(),
            )
        })
        .unwrap_or_default();
    apply_settings(
        &provider,
        gtk_settings.as_ref(),
        load_settings(),
        &system_theme_name,
        system_prefers_dark,
    );

    let directory = config_dir();
    let watched_settings_path = settings_path();
    if let Err(error) = fs::create_dir_all(&directory) {
        eprintln!("Veyra appearance: could not watch settings directory: {error}");
        return None;
    }
    let file = gio::File::for_path(&directory);
    let monitor = match file.monitor_directory(
        gio::FileMonitorFlags::WATCH_MOVES,
        None::<&gio::Cancellable>,
    ) {
        Ok(monitor) => monitor,
        Err(error) => {
            eprintln!("Veyra appearance: could not monitor settings directory: {error}");
            return None;
        }
    };

    let provider_for_change = provider.clone();
    let gtk_settings_for_change = gtk_settings.clone();
    let system_theme_name_for_change = system_theme_name.clone();
    let callback = Rc::new(on_change);
    monitor.connect_changed(move |_, file, other_file, _| {
        let changed_settings_path = file.path().as_deref() == Some(watched_settings_path.as_path())
            || other_file.and_then(|other| other.path()).as_deref()
                == Some(watched_settings_path.as_path());
        if !changed_settings_path {
            return;
        }
        let settings = load_settings();
        apply_settings(
            &provider_for_change,
            gtk_settings_for_change.as_ref(),
            settings,
            &system_theme_name_for_change,
            system_prefers_dark,
        );
        callback(settings);
    });

    Some(AppearanceMonitor { _monitor: monitor })
}

fn is_dark_theme(mode: ThemeMode, system_theme_name: &str, system_prefers_dark: bool) -> bool {
    match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => {
            system_prefers_dark
                || system_theme_name
                    .split(|character: char| !character.is_ascii_alphanumeric())
                    .any(|part| part.eq_ignore_ascii_case("dark"))
        }
    }
}

fn apply_settings(
    provider: &CssProvider,
    gtk_settings: Option<&Settings>,
    settings: DesktopSettings,
    system_theme_name: &str,
    system_prefers_dark: bool,
) {
    if let Some(gtk_settings) = gtk_settings {
        let prefers_dark = match settings.theme_mode {
            ThemeMode::System => system_prefers_dark,
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        };
        gtk_settings.set_gtk_application_prefer_dark_theme(prefers_dark);
    }

    let dark = is_dark_theme(settings.theme_mode, system_theme_name, system_prefers_dark);
    let (surface, foreground, muted, border, hover) = if dark {
        ("#182131", "#f3f6fb", "#b8c5d8", "#34445d", "#2b3a50")
    } else {
        ("#f5f7fb", "#172033", "#59677b", "#d3dbe7", "#e7edf6")
    };
    let accent = settings.accent_color.css_hex();
    let transition = if settings.effective().hover_transition_enabled() {
        "background-color 120ms ease"
    } else {
        "none"
    };
    let css = format!(
        r#"
window {{ color: {foreground}; }}
.veyra-surface {{ background-color: {surface}; color: {foreground}; border: 1px solid {border}; }}
.veyra-button {{ background-color: transparent; color: {foreground}; border: 0; border-radius: 9px; padding: 6px 10px; transition: {transition}; }}
.veyra-button:hover {{ background-color: {hover}; }}
.veyra-workspace-active {{ background-color: {hover}; color: {accent}; font-weight: 700; }}
.veyra-muted {{ color: {muted}; }}
.veyra-mark {{ color: {accent}; font-weight: 800; }}
.veyra-accent {{ color: {accent}; }}
.veyra-dock-item {{ background-color: {surface}; color: {foreground}; border: 1px solid {border}; border-radius: 13px; padding: 7px 9px; min-width: 60px; transition: {transition}; }}
.veyra-dock-item:hover {{ background-color: {hover}; }}
.veyra-dock-compact .veyra-dock-item {{ padding: 4px 6px; min-width: 48px; }}
.veyra-dock-glyph {{ color: {accent}; font-size: 22px; font-weight: 700; }}
.veyra-dock-compact .veyra-dock-glyph {{ font-size: 18px; }}
.veyra-dock-label {{ color: {foreground}; font-size: 10px; }}
.veyra-dock-compact .veyra-dock-label {{ font-size: 9px; }}
"#
    );
    provider.load_from_data(&css);
}

/// Load the settings file location without exposing or interpreting any
/// contents from external applications.
pub fn path_is_within_config(path: &Path) -> bool {
    path.starts_with(config_dir())
}

#[cfg(test)]
mod tests {
    use super::{format_clock, is_dark_theme};
    use veyra_settings_core::{ClockFormat, ThemeMode};

    #[test]
    fn clock_formats_are_deterministic_and_accessible() {
        let now = gtk::glib::DateTime::from_unix_utc(1_700_000_000)
            .expect("timestamp should be representable");
        let twenty_four = format_clock(&now, ClockFormat::TwentyFourHour).unwrap();
        let twelve = format_clock(&now, ClockFormat::TwelveHour).unwrap();
        assert!(twenty_four.contains(':'));
        assert!(twelve.contains(':'));
        assert!(twelve.ends_with("AM") || twelve.ends_with("PM"));
    }

    #[test]
    fn system_theme_mode_preserves_the_gtk_palette_choice() {
        assert!(is_dark_theme(ThemeMode::System, "Adwaita-dark", false));
        assert!(is_dark_theme(ThemeMode::System, "Adwaita", true));
        assert!(!is_dark_theme(ThemeMode::System, "Adwaita", false));
        assert!(is_dark_theme(ThemeMode::Dark, "Adwaita", false));
        assert!(!is_dark_theme(ThemeMode::Light, "Adwaita-dark", true));
    }
}
