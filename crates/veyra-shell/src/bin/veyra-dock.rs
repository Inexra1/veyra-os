use gtk::prelude::*;
use std::fs;
use std::path::PathBuf;
use gtk::{Application, Box as GtkBox, Button, Label, Orientation};
use veyra_shell::{configure_dock, install_shell_css, launch, shell_window};
use veyra_shell_core::{parse_dock_pins, visible_dock_items};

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
    let items = visible_dock_items(&pinned, &[]);

    let dock = GtkBox::new(Orientation::Horizontal, 8);
    dock.add_css_class("veyra-surface");
    dock.set_halign(gtk::Align::Center);
    dock.set_valign(gtk::Align::Center);
    dock.set_margin_start(8);
    dock.set_margin_end(8);
    dock.set_margin_top(6);
    dock.set_margin_bottom(6);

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
        let caption = Label::new(Some(&item.label));
        caption.add_css_class("veyra-dock-label");
        content.append(&icon);
        content.append(&caption);
        button.set_child(Some(&content));
        let command = command.to_owned();
        button.connect_clicked(move |_| {
            if !command.is_empty() {
                launch(&command);
            }
        });
        dock.append(&button);
    }

    window.set_child(Some(&dock));
    window.present();
}
