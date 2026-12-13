use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, CheckButton, ComboBoxText, Label, Orientation,
    ScrolledWindow,
};
use std::cell::Cell;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use veyra_appearance::{
    config_dir, load_settings, save_settings, watch_settings, AccentColor, ClockFormat,
    DesktopSettings, DockDensity, ThemeMode,
};
use veyra_launcher_core::AppCatalog;
use veyra_shell_core::{parse_dock_pins, DockItem};

const APP_ID: &str = "org.veyra.Settings";

fn dock_path() -> PathBuf {
    config_dir().join("dock.conf")
}

fn load_dock_pins() -> Vec<DockItem> {
    let contents = fs::read_to_string(dock_path())
        .unwrap_or_else(|_| include_str!("../../../config/dock/default.conf").to_owned());
    parse_dock_pins(&contents)
}

fn save_dock_pins(pins: &[DockItem]) {
    let path = dock_path();
    let Some(parent) = path.parent() else {
        eprintln!("Veyra Settings: invalid dock configuration directory");
        return;
    };
    if let Err(error) = fs::create_dir_all(parent) {
        eprintln!("Veyra Settings: could not create dock configuration directory: {error}");
        return;
    }

    let contents = pins
        .iter()
        .map(|item| format!("{}|{}\n", item.desktop_id, item.label))
        .collect::<String>();
    let temporary = parent.join(format!(".dock.conf.tmp-{}", std::process::id()));
    if let Err(error) = fs::write(&temporary, contents) {
        eprintln!("Veyra Settings: could not write dock configuration: {error}");
        return;
    }
    if let Err(error) = fs::rename(&temporary, &path) {
        let _ = fs::remove_file(&temporary);
        eprintln!("Veyra Settings: could not replace dock configuration: {error}");
    }
}

fn persist(settings: &DesktopSettings) {
    if let Err(error) = save_settings(settings) {
        eprintln!("Veyra Settings: could not save preferences: {error}");
    }
}

fn main() {
    let application = Application::builder().application_id(APP_ID).build();
    let appearance_watched = Cell::new(false);
    application.connect_activate(move |application| {
        if !appearance_watched.replace(true) {
            watch_settings(application, |_| {});
        }
        build_window(application);
    });
    application.run();
}

fn build_window(application: &Application) {
    let settings = Rc::new(RefCell::new(load_settings()));
    let window = ApplicationWindow::builder()
        .application(application)
        .title("Veyra Settings")
        .default_width(720)
        .default_height(700)
        .resizable(true)
        .build();

    let page = GtkBox::new(Orientation::Vertical, 16);
    page.set_margin_top(24);
    page.set_margin_bottom(24);
    page.set_margin_start(26);
    page.set_margin_end(26);

    let heading = Label::new(Some("Appearance & Shell"));
    heading.add_css_class("title-1");
    heading.add_css_class("veyra-accent");
    heading.set_halign(gtk::Align::Start);
    page.append(&heading);

    let intro = Label::new(Some(
        "Choose a calm Veyra look and tune the shell controls. Appearance changes apply to running Veyra GTK apps; preferences are saved for this user.",
    ));
    intro.set_wrap(true);
    intro.set_halign(gtk::Align::Start);
    intro.add_css_class("dim-label");
    page.append(&intro);

    append_section_heading(&page, "Theme and colour");
    let theme = combo_row(
        &page,
        "Theme",
        &[
            ("system", "System preference"),
            ("light", "Light"),
            ("dark", "Dark"),
        ],
        theme_id(settings.borrow().theme_mode),
    );
    let settings_for_theme = Rc::clone(&settings);
    theme.connect_changed(move |combo| {
        let Some(mode) = combo.active_id().and_then(|id| parse_theme(&id)) else {
            return;
        };
        let mut settings = settings_for_theme.borrow_mut();
        settings.theme_mode = mode;
        persist(&settings);
    });

    let accent = combo_row(
        &page,
        "Accent colour",
        &[
            ("veyra_blue", "Veyra blue"),
            ("teal", "Teal"),
            ("violet", "Violet"),
            ("amber", "Amber"),
        ],
        accent_id(settings.borrow().accent_color),
    );
    let settings_for_accent = Rc::clone(&settings);
    accent.connect_changed(move |combo| {
        let Some(color) = combo.active_id().and_then(|id| parse_accent(&id)) else {
            return;
        };
        let mut settings = settings_for_accent.borrow_mut();
        settings.accent_color = color;
        persist(&settings);
    });

    append_section_heading(&page, "Panel and dock");
    let clock = combo_row(
        &page,
        "Clock format",
        &[
            ("local", "Follow system locale"),
            ("twenty_four_hour", "24-hour"),
            ("twelve_hour", "12-hour"),
        ],
        clock_id(settings.borrow().clock_format),
    );
    let settings_for_clock = Rc::clone(&settings);
    clock.connect_changed(move |combo| {
        let Some(format) = combo.active_id().and_then(|id| parse_clock(&id)) else {
            return;
        };
        let mut settings = settings_for_clock.borrow_mut();
        settings.clock_format = format;
        persist(&settings);
    });

    let density = combo_row(
        &page,
        "Dock size",
        &[("compact", "Compact"), ("comfortable", "Comfortable")],
        density_id(settings.borrow().dock_density),
    );
    let settings_for_density = Rc::clone(&settings);
    density.connect_changed(move |combo| {
        let Some(density) = combo.active_id().and_then(|id| parse_density(&id)) else {
            return;
        };
        let mut settings = settings_for_density.borrow_mut();
        settings.dock_density = density;
        persist(&settings);
    });

    add_setting_toggle(
        &page,
        "Show system resource summary",
        "Show the low-frequency RAM and load summary in the top panel.",
        settings.borrow().show_resource_summary,
        &settings,
        |settings, enabled| settings.show_resource_summary = enabled,
    );

    append_section_heading(&page, "Motion and accessibility");
    add_setting_toggle(
        &page,
        "Reduce motion",
        "Disables Veyra's optional short hover transitions. The shell uses no continuous animation, blur or default dock magnification.",
        settings.borrow().reduce_motion,
        &settings,
        |settings, enabled| settings.reduce_motion = enabled,
    );
    let motion_note = Label::new(Some(
        "Window animations, live wallpaper, transparency, blur and compositor decoration controls are not exposed: the current labwc session has no verified Veyra integration for them. No global application menus are implied.",
    ));
    motion_note.set_wrap(true);
    motion_note.set_halign(gtk::Align::Start);
    motion_note.add_css_class("dim-label");
    page.append(&motion_note);

    append_section_heading(&page, "Dock favourites");
    let dock_help = Label::new(Some(
        "Pin any currently installed application. The order of existing pins is kept; new favourites are appended. Changes update the dock without restarting the session.",
    ));
    dock_help.set_wrap(true);
    dock_help.set_halign(gtk::Align::Start);
    dock_help.add_css_class("dim-label");
    page.append(&dock_help);

    let dock_pins = Rc::new(RefCell::new(load_dock_pins()));
    let mut apps = AppCatalog::load()
        .map(|catalog| catalog.entries())
        .unwrap_or_default();
    apps.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.desktop_id.cmp(&right.desktop_id))
    });
    if apps.is_empty() {
        let unavailable = Label::new(Some("No application entries are available yet."));
        unavailable.add_css_class("dim-label");
        unavailable.set_halign(gtk::Align::Start);
        page.append(&unavailable);
    } else {
        for app in apps {
            let desktop_id = app.desktop_id;
            let label = app.name;
            let toggle = CheckButton::with_label(&label);
            toggle.set_active(
                dock_pins
                    .borrow()
                    .iter()
                    .any(|item| item.desktop_id == desktop_id),
            );
            let pins_for_toggle = Rc::clone(&dock_pins);
            let desktop_id_for_toggle = desktop_id.clone();
            let label_for_toggle = label.clone();
            toggle.connect_toggled(move |button| {
                let mut pins = pins_for_toggle.borrow_mut();
                if button.is_active() {
                    if !pins
                        .iter()
                        .any(|item| item.desktop_id == desktop_id_for_toggle)
                    {
                        pins.push(DockItem {
                            desktop_id: desktop_id_for_toggle.clone(),
                            label: label_for_toggle.clone(),
                            pinned: true,
                            running: false,
                        });
                    }
                } else {
                    pins.retain(|item| item.desktop_id != desktop_id_for_toggle);
                }
                save_dock_pins(&pins);
            });
            page.append(&toggle);
        }
    }

    let path_note = Label::new(Some(&format!(
        "Preferences: {}  ·  Dock favourites: {}",
        veyra_appearance::settings_path().display(),
        dock_path().display()
    )));
    path_note.set_wrap(true);
    path_note.set_selectable(true);
    path_note.set_halign(gtk::Align::Start);
    path_note.add_css_class("dim-label");
    page.append(&path_note);

    let scroll = ScrolledWindow::builder()
        .child(&page)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build();
    window.set_child(Some(&scroll));
    window.present();
}

fn append_section_heading(page: &GtkBox, title: &str) {
    let separator = gtk::Separator::new(Orientation::Horizontal);
    page.append(&separator);
    let heading = Label::new(Some(title));
    heading.add_css_class("title-2");
    heading.set_halign(gtk::Align::Start);
    page.append(&heading);
}

fn combo_row(page: &GtkBox, label: &str, values: &[(&str, &str)], active_id: &str) -> ComboBoxText {
    let row = GtkBox::new(Orientation::Horizontal, 16);
    let heading = Label::new(Some(label));
    heading.set_halign(gtk::Align::Start);
    heading.set_hexpand(true);
    let combo = ComboBoxText::new();
    heading.set_mnemonic_widget(Some(&combo));
    combo.set_tooltip_text(Some(label));
    for (id, display) in values {
        combo.append(Some(id), display);
    }
    combo.set_active_id(Some(active_id));
    combo.set_hexpand(false);
    row.append(&heading);
    row.append(&combo);
    page.append(&row);
    combo
}

fn add_setting_toggle(
    page: &GtkBox,
    title: &str,
    description: &str,
    initial_value: bool,
    settings: &Rc<RefCell<DesktopSettings>>,
    update: impl Fn(&mut DesktopSettings, bool) + 'static,
) {
    let row = GtkBox::new(Orientation::Vertical, 4);
    let toggle = CheckButton::with_label(title);
    toggle.set_halign(gtk::Align::Start);
    toggle.set_tooltip_text(Some(description));
    toggle.set_active(initial_value);

    let detail = Label::new(Some(description));
    detail.set_wrap(true);
    detail.set_halign(gtk::Align::Start);
    detail.set_margin_start(28);
    detail.add_css_class("dim-label");
    let settings_for_toggle = Rc::clone(settings);
    toggle.connect_toggled(move |button| {
        let mut settings = settings_for_toggle.borrow_mut();
        update(&mut settings, button.is_active());
        persist(&settings);
    });

    row.append(&toggle);
    row.append(&detail);
    page.append(&row);
}

fn theme_id(value: ThemeMode) -> &'static str {
    match value {
        ThemeMode::System => "system",
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
    }
}

fn parse_theme(value: &str) -> Option<ThemeMode> {
    match value {
        "system" => Some(ThemeMode::System),
        "light" => Some(ThemeMode::Light),
        "dark" => Some(ThemeMode::Dark),
        _ => None,
    }
}

fn accent_id(value: AccentColor) -> &'static str {
    match value {
        AccentColor::VeyraBlue => "veyra_blue",
        AccentColor::Teal => "teal",
        AccentColor::Violet => "violet",
        AccentColor::Amber => "amber",
    }
}

fn parse_accent(value: &str) -> Option<AccentColor> {
    match value {
        "veyra_blue" => Some(AccentColor::VeyraBlue),
        "teal" => Some(AccentColor::Teal),
        "violet" => Some(AccentColor::Violet),
        "amber" => Some(AccentColor::Amber),
        _ => None,
    }
}

fn clock_id(value: ClockFormat) -> &'static str {
    match value {
        ClockFormat::Local => "local",
        ClockFormat::TwentyFourHour => "twenty_four_hour",
        ClockFormat::TwelveHour => "twelve_hour",
    }
}

fn parse_clock(value: &str) -> Option<ClockFormat> {
    match value {
        "local" => Some(ClockFormat::Local),
        "twenty_four_hour" => Some(ClockFormat::TwentyFourHour),
        "twelve_hour" => Some(ClockFormat::TwelveHour),
        _ => None,
    }
}

fn density_id(value: DockDensity) -> &'static str {
    match value {
        DockDensity::Compact => "compact",
        DockDensity::Comfortable => "comfortable",
    }
}

fn parse_density(value: &str) -> Option<DockDensity> {
    match value {
        "compact" => Some(DockDensity::Compact),
        "comfortable" => Some(DockDensity::Comfortable),
        _ => None,
    }
}
