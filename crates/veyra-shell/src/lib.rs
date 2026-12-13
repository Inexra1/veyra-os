//! Shared GTK4 and Wayland layer-shell helpers for Veyra's panel and dock.

pub mod activation;
pub use activation::activate_application;
pub mod toplevels;
pub use toplevels::{spawn_toplevel_monitor, RunningWindow};
pub mod system_status;
pub use system_status::{read_system_status, SystemStatus};
pub mod workspaces;
pub use workspaces::{activate_workspace, spawn_workspace_monitor, WorkspaceSnapshot};

use gtk::glib::object::ObjectType;
use gtk::{Application, ApplicationWindow};
use std::path::Path;
use std::process::Command;
use veyra_appearance::ClockFormat;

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
pub fn shell_window(app: &Application, title: &str, width: i32, height: i32) -> ApplicationWindow {
    ApplicationWindow::builder()
        .application(app)
        .title(title)
        .default_width(width)
        .default_height(height)
        .decorated(false)
        .resizable(false)
        .build()
}

/// Whether a named executable is available in the current session's PATH.
pub fn command_available(program: &str) -> bool {
    if program.contains('/') {
        return Path::new(program).is_file();
    }
    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .any(|directory| directory.join(program).is_file())
}

/// Start a desktop command without blocking the GTK event loop.
pub fn launch(program: &str) {
    let _ = launch_with_args(program, &[]);
}

/// Start a desktop command with fixed arguments without blocking GTK.
pub fn launch_with_args(program: &str, args: &[&str]) -> bool {
    match Command::new(program).args(args).spawn() {
        Ok(_) => true,
        Err(error) => {
            eprintln!("Veyra shell: could not start {program}: {error}");
            false
        }
    }
}

/// Update a panel label using a saved clock-format preference.
pub fn update_clock(button: &gtk::MenuButton, format: ClockFormat) {
    let value = gtk::glib::DateTime::now_local()
        .ok()
        .and_then(|now| veyra_appearance::format_clock(&now, format))
        .unwrap_or_else(|| "Time unavailable".to_owned());
    button.set_label(&value);
}
