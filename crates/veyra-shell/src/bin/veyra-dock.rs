use gtk::prelude::*;
use gtk::{Application, Box as GtkBox, Button, Label, Orientation};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use veyra_shell::{
    activate_application, configure_dock, install_shell_css, launch, shell_window,
    spawn_toplevel_monitor, RunningWindow,
};
use veyra_shell_core::{
    parse_dock_pins, running_dock_entries, visible_dock_items, wayland_app_id_for_dock_entry,
    DockItem,
};

const DEFAULT_PINS: &str = include_str!("../../../../config/dock/default.conf");

const APP_ID: &str = "org.veyra.Dock";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_dock);
    app.run();
}

fn user_pin_file() -> Option<PathBuf> {
    let config_root = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(config_root.join("veyra/dock.conf"))
}

fn build_dock(app: &Application) {
    install_shell_css();

    let window = shell_window(app, "Veyra Dock", 440, 82);
    configure_dock(&window);

    let pin_contents = user_pin_file()
        .and_then(|path| fs::read_to_string(path).ok())
        .unwrap_or_else(|| DEFAULT_PINS.to_owned());
    let pinned = parse_dock_pins(&pin_contents);

    let dock = GtkBox::new(Orientation::Horizontal, 8);
    dock.add_css_class("veyra-surface");
    dock.set_halign(gtk::Align::Center);
    dock.set_valign(gtk::Align::Center);
    dock.set_margin_start(8);
    dock.set_margin_end(8);
    dock.set_margin_top(6);
    dock.set_margin_bottom(6);

    render_items(&dock, &pinned, &[]);
    window.set_child(Some(&dock));
    window.present();

    // The monitor runs only for this dock process and receives compositor
    // events; it is not installed as a separate always-running service.
    let (sender, receiver) = mpsc::channel();
    let _monitor = spawn_toplevel_monitor(sender);

    let dock_for_updates = dock.clone();
    let pinned_for_updates = pinned.clone();
    gtk::glib::timeout_add_local(Duration::from_millis(500), move || {
        let mut latest = None;
        while let Ok(snapshot) = receiver.try_recv() {
            latest = Some(snapshot);
        }
        if let Some(windows) = latest {
            render_items(&dock_for_updates, &pinned_for_updates, &windows);
        }
        gtk::glib::ControlFlow::Continue
    });
}

fn render_items(dock: &GtkBox, pinned: &[DockItem], windows: &[RunningWindow]) {
    while let Some(child) = dock.first_child() {
        dock.remove(&child);
    }

    let running_app_ids: Vec<String> = windows.iter().map(|window| window.app_id.clone()).collect();
    let running = running_dock_entries(pinned, &running_app_ids);
    let items = visible_dock_items(pinned, &running);

    for item in items {
        let (glyph, command) = match item.desktop_id.as_str() {
            "veyra-launcher.desktop" => ("◇", "veyra-launcher"),
            "pcmanfm.desktop" => ("▱", "pcmanfm"),
            "foot.desktop" => ("⌁", "foot"),
            "org.veyra.Settings.desktop" => ("✳", "veyra-settings"),
            _ => ("·", ""),
        };

        let button = Button::new();
        button.add_css_class("veyra-dock-item");
        let content = GtkBox::new(Orientation::Vertical, 2);
        content.set_halign(gtk::Align::Center);
        let icon = Label::new(Some(glyph));
        icon.add_css_class("veyra-dock-glyph");
        let caption_text = if item.running {
            format!("{} •", item.label)
        } else {
            item.label
        };
        let caption = Label::new(Some(&caption_text));
        caption.add_css_class("veyra-dock-label");
        content.append(&icon);
        content.append(&caption);
        button.set_child(Some(&content));
        let command = command.to_owned();
        let app_id = wayland_app_id_for_dock_entry(&item.desktop_id).map(str::to_owned);
        let is_running = item.running;
        button.connect_clicked(move |_| {
            if is_running {
                if let Some(app_id) = app_id.as_deref() {
                    if activate_application(app_id) {
                        return;
                    }
                }
            }
            if !command.is_empty() {
                launch(&command);
            }
        });
        dock.append(&button);
    }
}
