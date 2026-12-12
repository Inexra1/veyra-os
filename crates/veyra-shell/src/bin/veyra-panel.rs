use gtk::prelude::*;
use gtk::{Application, Box as GtkBox, Button, Label, Orientation};
use veyra_shell::{
    configure_panel, install_shell_css, launch, shell_window, update_clock,
};

const APP_ID: &str = "org.veyra.Panel";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_panel);
    app.run();
}

fn build_panel(app: &Application) {
    install_shell_css();

    let window = shell_window(app, "Veyra Panel", APP_ID, 1200, 38);
    configure_panel(&window);

    let bar = GtkBox::new(Orientation::Horizontal, 10);
    bar.add_css_class("veyra-surface");
    bar.set_margin_start(0);
    bar.set_margin_end(0);
    bar.set_margin_top(0);
    bar.set_margin_bottom(0);

    let brand = Button::with_label("◇  Veyra");
    brand.add_css_class("veyra-button");
    brand.add_css_class("veyra-mark");
    brand.connect_clicked(|_| launch("veyra-launcher"));
    bar.append(&brand);

    let workspace = Label::new(Some("Workspace 1"));
    workspace.add_css_class("veyra-muted");
    workspace.set_margin_start(12);
    bar.append(&workspace);

    let spacer = GtkBox::new(Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    bar.append(&spacer);

    let apps = Button::with_label("Applications");
    apps.add_css_class("veyra-button");
    apps.connect_clicked(|_| launch("veyra-launcher"));
    bar.append(&apps);

    let settings = Button::with_label("Settings");
    settings.add_css_class("veyra-button");
    settings.connect_clicked(|_| launch("veyra-settings"));
    bar.append(&settings);

    let clock = Label::new(None);
    clock.add_css_class("veyra-muted");
    clock.set_margin_start(8);
    clock.set_margin_end(16);
    update_clock(&clock);
    bar.append(&clock);

    let clock_for_tick = clock.clone();
    gtk::glib::timeout_add_seconds_local(30, move || {
        update_clock(&clock_for_tick);
        gtk::glib::ControlFlow::Continue
    });

    window.set_child(Some(&bar));
    window.present();
}
