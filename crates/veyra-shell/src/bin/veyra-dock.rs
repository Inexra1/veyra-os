use gtk::prelude::*;
use gtk::{Application, Box as GtkBox, Button, Label, Orientation};
use veyra_shell::{configure_dock, install_shell_css, launch, shell_window};
use veyra_shell_core::{visible_dock_items, DockItem};

const APP_ID: &str = "org.veyra.Dock";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_dock);
    app.run();
}

fn build_dock(app: &Application) {
    install_shell_css();

    let window = shell_window(app, "Veyra Dock", APP_ID, 440, 82);
    configure_dock(&window);

    let pinned = vec![
        DockItem {
            desktop_id: "veyra-launcher.desktop".to_owned(),
            label: "Apps".to_owned(),
            pinned: true,
            running: false,
        },
        DockItem {
            desktop_id: "pcmanfm.desktop".to_owned(),
            label: "Files".to_owned(),
            pinned: true,
            running: false,
        },
        DockItem {
            desktop_id: "foot.desktop".to_owned(),
            label: "Terminal".to_owned(),
            pinned: true,
            running: false,
        },
        DockItem {
            desktop_id: "veyra-settings.desktop".to_owned(),
            label: "Settings".to_owned(),
            pinned: true,
            running: false,
        },
    ];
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
            "veyra-settings.desktop" => ("✳", "veyra-settings"),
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
