use gtk::prelude::*;
use gtk::{Application, Box as GtkBox, Button, Label, Orientation};
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::Duration;
use veyra_shell::{
    activate_workspace, configure_panel, install_shell_css, launch, read_system_status,
    shell_window, spawn_workspace_monitor, update_clock, WorkspaceSnapshot,
};

const APP_ID: &str = "org.veyra.Panel";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_panel);
    app.run();
}

fn build_panel(app: &Application) {
    install_shell_css();

    let window = shell_window(app, "Veyra Panel", 1200, 38);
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

    let workspace = Label::new(Some("Workspaces unavailable"));
    workspace.add_css_class("veyra-muted");
    workspace.set_margin_start(12);
    bar.append(&workspace);

    let mut workspace_buttons = HashMap::new();
    for workspace_name in ["Home", "Work", "Study", "Extra"] {
        let switch = Button::with_label(workspace_name);
        switch.add_css_class("veyra-button");
        switch.set_sensitive(false);
        workspace_buttons.insert(workspace_name.to_owned(), switch.clone());
        switch.connect_clicked(move |_| {
            let workspace_name = workspace_name.to_owned();
            std::thread::spawn(move || {
                let _ = activate_workspace(&workspace_name);
            });
        });
        bar.append(&switch);
    }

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

    let monitor = Button::with_label("Monitor");
    monitor.add_css_class("veyra-button");
    monitor.connect_clicked(|_| launch("veyra-monitor"));
    bar.append(&monitor);

    let network = Button::with_label("Network —");
    network.add_css_class("veyra-button");
    network.set_tooltip_text(Some("Open network settings"));
    network.connect_clicked(|_| launch("nm-connection-editor"));
    bar.append(&network);

    let audio = Button::with_label("Audio —");
    audio.add_css_class("veyra-button");
    audio.set_tooltip_text(Some("Open audio controls"));
    audio.connect_clicked(|_| launch("pavucontrol"));
    bar.append(&audio);

    let battery = Label::new(Some("Battery —"));
    battery.add_css_class("veyra-muted");
    bar.append(&battery);

    let resources = Label::new(Some("System —"));
    resources.add_css_class("veyra-muted");
    bar.append(&resources);

    let clock = Label::new(None);
    clock.add_css_class("veyra-muted");
    clock.set_margin_start(8);
    clock.set_margin_end(16);
    update_clock(&clock);
    bar.append(&clock);

    let (workspace_sender, workspace_receiver) = mpsc::channel();
    let _workspace_monitor = spawn_workspace_monitor(workspace_sender);
    let workspace_for_updates = workspace.clone();
    gtk::glib::timeout_add_local(Duration::from_millis(500), move || {
        let mut latest: Option<Vec<WorkspaceSnapshot>> = None;
        while let Ok(snapshot) = workspace_receiver.try_recv() {
            latest = Some(snapshot);
        }
        if let Some(workspaces) = latest {
            for (name, button) in &workspace_buttons {
                let available = workspaces.iter().any(|item| &item.name == name);
                let active = workspaces
                    .iter()
                    .any(|item| item.active && &item.name == name);
                button.set_sensitive(available);
                if active {
                    button.add_css_class("veyra-workspace-active");
                } else {
                    button.remove_css_class("veyra-workspace-active");
                }
            }
            let active = workspaces.iter().find(|item| item.active);
            let label = active
                .map(|item| item.name.as_str())
                .unwrap_or("No active workspace reported");
            workspace_for_updates.set_text(label);
        }
        gtk::glib::ControlFlow::Continue
    });

    let network_for_tick = network.clone();
    let audio_for_tick = audio.clone();
    let battery_for_tick = battery.clone();
    let resources_for_tick = resources.clone();
    gtk::glib::timeout_add_seconds_local(5, move || {
        let status = read_system_status();
        network_for_tick.set_label(&status.network);
        audio_for_tick.set_label(&status.audio);
        battery_for_tick.set_text(&status.battery);
        resources_for_tick.set_text(&status.resources);
        gtk::glib::ControlFlow::Continue
    });

    let clock_for_tick = clock.clone();
    gtk::glib::timeout_add_seconds_local(30, move || {
        update_clock(&clock_for_tick);
        gtk::glib::ControlFlow::Continue
    });

    window.set_child(Some(&bar));
    window.present();
}
