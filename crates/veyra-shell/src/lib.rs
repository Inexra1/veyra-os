//! Shared GTK4 and Wayland layer-shell helpers for Veyra's panel and dock.

use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, CssProvider, Display, StyleContext};
use std::process::Command;

unsafe extern "C" {
    fn veyra_layer_shell_configure_panel(window: *mut gtk::ffi::GtkWindow);
    fn veyra_layer_shell_configure_dock(window: *mut gtk::ffi::GtkWindow);
}

/// Configure a window as a top-anchored, space-reserving Veyra panel.
pub fn configure_panel(window: &ApplicationWindow) {
    // SAFETY: the pointer is a live GTK window and configuration happens
    // before the window is presented or realized.
    unsafe { veyra_layer_shell_configure_panel(window.as_ptr().cast()) };
}

/// Configure a centered bottom layer-shell surface for the dock.
pub fn configure_dock(window: &ApplicationWindow) {
    // SAFETY: the pointer is a live GTK window and configuration happens
    // before the window is presented or realized.
    unsafe { veyra_layer_shell_configure_dock(window.as_ptr().cast()) };
}

/// Create a borderless GTK application window for a shell surface.
pub fn shell_window(
    app: &Application,
    title: &str,
    width: i32,
    height: i32,
) -> ApplicationWindow {
    ApplicationWindow::builder()
        .application(app)
        .title(title)
        .default_width(width)
        .default_height(height)
        .decorated(false)
        .resizable(false)
        .build()
}

/// Install a small, opaque-by-default Veyra visual theme.
pub fn install_shell_css() {
    let Some(display) = Display::default() else {
        return;
    };
    let provider = CssProvider::new();
    provider.load_from_data(
        r#"window { background: transparent; }
        .veyra-surface { background: #182131; color: #f3f6fb; border: 1px solid #34445d; }
        .veyra-button { background: transparent; color: #f3f6fb; border: 0; border-radius: 9px; padding: 6px 12px; }
        .veyra-button:hover { background: #2b3a50; }
        .veyra-muted { color: #b8c5d8; }
        .veyra-mark { color: #82b4ff; font-weight: 800; }
        .veyra-dock-item { background: #202d40; color: #f3f6fb; border: 1px solid #3a4b64; border-radius: 13px; padding: 8px 10px; min-width: 66px; }
        .veyra-dock-item:hover { background: #30425c; }
        .veyra-dock-glyph { color: #91bdff; font-size: 22px; font-weight: 700; }
        .veyra-dock-label { color: #e4ebf5; font-size: 10px; }"#,
    );ared GTK4 and Wayland layer-shell helpers for Veyra's panel and dock.

use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, CssProvider, Display, StyleContext};
use std::process::Command;

unsafe extern "C" {
    fn veyra_layer_shell_configure_panel(window: *mut gtk::ffi::GtkWindow);
    fn veyra_layer_shell_configure_dock(window: *mut gtk::ffi::GtkWindow);
}

/// Configure a window as a top-anchored, space-reserving Veyra panel.
pub fn configure_panel(window: &ApplicationWindow) {
    // SAFETY: the pointer is a live GTK window and configuration happens
    // before the window is presented or realized.
    unsafe { veyra_layer_shell_configure_panel(window.as_ptr().cast()) };
}

/// Configure a centered bottom layer-shell surface for the dock.
pub fn configure_dock(window: &ApplicationWindow) {
    // SAFETY: the pointer is a live GTK window and configuration happens
    // before the window is presented or realized.
    unsafe { veyra_layer_shell_configure_dock(window.as_ptr().cast()) };
}

/// Create a borderless GTK application window for a shell surface.
pub fn shell_window(
    app: &Application,
    title: &str,
    width: i32,
    height: i32,
) -> ApplicationWindow {
    ApplicationWindow::builder()
        .application(app)
        .title(title)
        .default_width(width)
        .default_height(height)
        .decorated(false)
        .resizable(false)
        .build()
}

/// Install a small, opaque-by-default Veyra visual theme.
pub fn install_shell_css() {
    let Some(display) = Display::default() else {
        return;
    };
    let provider = CssProvider::new();
    provider.load_from_data(
        "window { background: transparent; }\
         .veyra-surface { background: #182131; color: #f3f6fb; border: 1px solid #34445d; }\
         .veyra-button { background: transparent; color: #f3f6fb; border: 0; border-radius: 9px; padding: 6px 12px; }\
         .veyra-button:hover { background: #2b3a50; }\
         .veyra-muted { color: #b8c5d8; }\
         .veyra-mark { color: #82b4ff; font-weight: 800; }\
         .veyra-dock-item { background: #202d40; color: #f3f6fb; border: 1px solid #3a4b64; border-radius: 13px; padding: 8px 10px; min-width: 66px; }\
         .veyra-dock-item:hover { background: #30425c; }\
         .veyra-dock-glyph { color: #91bdff; font-size: 22px; font-weight: 700; }\
         .veyra-dock-label { color: #e4ebf5; font-size: 10px; }",
    );
    StyleContext::add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

/// Start a desktop application without blocking the GTK event loop.
pub fn launch(program: &str) {
    if let Err(error) = Command::new(program).spawn() {
        eprintln!("Veyra shell: could not start {program}: {error}");
    }
}

/// Update a clock label from the local system clock.
pub fn update_clock(label: &gtk::Label) {
    let value = gtk::glib::DateTime::now_local()
        .ok()
        .and_then(|now| now.format("%a  %d %b  %H:%M").ok())
        .map(|formatted| formatted.to_string())
        .unwrap_or_else(|| "Time unavailable".to_owned());
    label.set_text(&value);
}
