use gtk::prelude::*;
use gtk::{Application, Box as GtkBox, Button, Label, MenuButton, Orientation, Popover};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::Duration;
use veyra_appearance::{
    load_settings, spawn_status_monitor, watch_settings, ClockFormat, DesktopSettings,
};
use veyra_launcher_core::{application_name_for_id, AppCatalog};
use veyra_shell::{
    activate_workspace, command_available, configure_panel, launch, launch_with_args,
    read_system_status, shell_window, spawn_toplevel_monitor, spawn_workspace_monitor,
    update_clock, RunningWindow, WorkspaceSnapshot,
};

const APP_ID: &str = "org.veyra.Panel";
const WORKSPACES: [&str; 4] = ["Home", "Work", "Study", "Extra"];

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    let activated = Cell::new(false);
    app.connect_activate(move |application| {
        build_panel(application, !activated.replace(true));
    });
    app.run();
}

fn build_panel(application: &Application, first_activation: bool) {
    let window = shell_window(application, "Veyra Panel", 1024, 38);
    configure_panel(&window);

    let bar = GtkBox::new(Orientation::Horizontal, 6);
    bar.add_css_class("veyra-surface");

    let brand = MenuButton::new();
    let brand_label = Label::new(Some("◇  Veyra"));
    brand_label.add_css_class("veyra-mark");
    brand.set_child(Some(&brand_label));
    brand.set_tooltip_text(Some("Veyra menu. Keyboard: Tab to focus, Enter to open."));
    let menu = Popover::new();
    let menu_items = GtkBox::new(Orientation::Vertical, 4);
    menu_items.set_margin_top(8);
    menu_items.set_margin_bottom(8);
    menu_items.set_margin_start(8);
    menu_items.set_margin_end(8);
    for (label, program) in [
        ("Applications", "veyra-launcher"),
        ("Settings", "veyra-settings"),
        ("System Monitor", "veyra-monitor"),
        ("Terminal", "foot"),
        ("Files", "pcmanfm"),
        ("Lock screen", "swaylock"),
    ] {
        append_menu_action(&menu_items, label, program);
    }
    menu.set_child(Some(&menu_items));
    brand.set_popover(Some(&menu));
    bar.append(&brand);

    let active_app = Label::new(Some("Desktop"));
    active_app.add_css_class("veyra-muted");
    active_app.set_ellipsize(gtk::pango::EllipsizeMode::End);
    active_app.set_max_width_chars(20);
    active_app.set_tooltip_text(Some(
        "Active application name; Veyra does not provide global app menus.",
    ));
    bar.append(&active_app);

    let workspace_button = MenuButton::new();
    let workspace_label = Label::new(Some("Workspaces"));
    workspace_button.set_child(Some(&workspace_label));
    workspace_button.add_css_class("veyra-button");
    workspace_button.set_tooltip_text(Some("Choose a workspace"));
    let workspace_popover = Popover::new();
    let workspace_menu = GtkBox::new(Orientation::Vertical, 2);
    workspace_menu.set_margin_top(6);
    workspace_menu.set_margin_bottom(6);
    workspace_menu.set_margin_start(6);
    workspace_menu.set_margin_end(6);
    let mut workspace_buttons = HashMap::new();
    for name in WORKSPACES {
        let button = Button::with_label(name);
        button.add_css_class("veyra-button");
        button.set_sensitive(false);
        let selected_name = name.to_owned();
        button.connect_clicked(move |_| {
            let workspace_name = selected_name.clone();
            std::thread::spawn(move || {
                let _ = activate_workspace(&workspace_name);
            });
        });
        drop(workspace_buttons.insert(name.to_owned(), button.clone()));
        workspace_menu.append(&button);
    }
    workspace_popover.set_child(Some(&workspace_menu));
    workspace_button.set_popover(Some(&workspace_popover));
    bar.append(&workspace_button);

    let left_spacer = GtkBox::new(Orientation::Horizontal, 0);
    left_spacer.set_hexpand(true);
    bar.append(&left_spacer);

    let settings = load_settings();
    let clock_label = Label::new(None);
    clock_label.add_css_class("veyra-muted");
    update_clock(&clock_label, settings.clock_format);
    let clock = MenuButton::new();
    clock.set_child(Some(&clock_label));
    clock.add_css_class("veyra-button");
    clock.set_tooltip_text(Some("Open the calendar"));
    let calendar = gtk::Calendar::new();
    let calendar_popover = Popover::new();
    calendar_popover.set_child(Some(&calendar));
    clock.set_popover(Some(&calendar_popover));
    bar.append(&clock);

    let right_spacer = GtkBox::new(Orientation::Horizontal, 0);
    right_spacer.set_hexpand(true);
    bar.append(&right_spacer);

    let notifications = MenuButton::new();
    let notifications_label = Label::new(Some("Notifications"));
    notifications.set_child(Some(&notifications_label));
    notifications.add_css_class("veyra-button");
    notifications.set_tooltip_text(Some("Notification controls"));
    let notifications_popover = Popover::new();
    let notification_actions = GtkBox::new(Orientation::Vertical, 6);
    notification_actions.set_margin_top(8);
    notification_actions.set_margin_bottom(8);
    notification_actions.set_margin_start(8);
    notification_actions.set_margin_end(8);
    let notification_status = Label::new(Some(if command_available("makoctl") {
        "Mako notification controls"
    } else {
        "Mako controls unavailable"
    }));
    notification_status.set_halign(gtk::Align::Start);
    notification_actions.append(&notification_status);
    let dismiss = Button::with_label("Dismiss all notifications");
    dismiss.set_sensitive(command_available("makoctl"));
    dismiss.connect_clicked(|_| {
        let _ = launch_with_args("makoctl", &["dismiss", "--all"]);
    });
    notification_actions.append(&dismiss);
    let restore = Button::with_label("Restore last dismissed");
    restore.set_sensitive(command_available("makoctl"));
    restore.connect_clicked(|_| {
        let _ = launch_with_args("makoctl", &["restore"]);
    });
    notification_actions.append(&restore);
    notifications_popover.set_child(Some(&notification_actions));
    notifications.set_popover(Some(&notifications_popover));
    bar.append(&notifications);

    let network = Button::with_label("Network —");
    network.add_css_class("veyra-button");
    network.set_sensitive(command_available("nm-connection-editor"));
    network.set_tooltip_text(Some(if command_available("nm-connection-editor") {
        "Open network connections"
    } else {
        "Network settings unavailable: nm-connection-editor is not installed"
    }));
    network.connect_clicked(|_| launch("nm-connection-editor"));
    bar.append(&network);

    let audio = Button::with_label("Audio —");
    audio.add_css_class("veyra-button");
    audio.set_sensitive(command_available("pavucontrol"));
    audio.set_tooltip_text(Some(if command_available("pavucontrol") {
        "Open audio controls"
    } else {
        "Audio controls unavailable: pavucontrol is not installed"
    }));
    audio.connect_clicked(|_| launch("pavucontrol"));
    bar.append(&audio);

    let battery = Button::with_label("Battery —");
    battery.add_css_class("veyra-button");
    battery.set_tooltip_text(Some("Open power and battery tools in System Monitor"));
    battery.connect_clicked(|_| launch("veyra-monitor"));
    bar.append(&battery);

    let resources = Button::with_label("System —");
    resources.add_css_class("veyra-button");
    resources.set_tooltip_text(Some("Open System Monitor"));
    resources.set_visible(settings.show_resource_summary);
    resources.connect_clicked(|_| launch("veyra-monitor"));
    bar.append(&resources);

    let (workspace_sender, workspace_receiver) = mpsc::channel();
    let _workspace_monitor = spawn_workspace_monitor(workspace_sender);
    let workspace_label_for_updates = workspace_label.clone();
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
            workspace_label_for_updates.set_text(
                active
                    .map(|item| item.name.as_str())
                    .unwrap_or("Workspace —"),
            );
        }
        gtk::glib::ControlFlow::Continue
    });

    let (toplevel_sender, toplevel_receiver) = mpsc::channel();
    let _toplevel_monitor = spawn_toplevel_monitor(toplevel_sender);
    let catalog_entries = AppCatalog::load()
        .map(|catalog| catalog.entries())
        .unwrap_or_default();
    let active_app_for_updates = active_app.clone();
    gtk::glib::timeout_add_local(Duration::from_millis(500), move || {
        let mut latest: Option<Vec<RunningWindow>> = None;
        while let Ok(snapshot) = toplevel_receiver.try_recv() {
            latest = Some(snapshot);
        }
        if let Some(windows) = latest {
            let active = windows.iter().find(|window| window.active);
            let label = active
                .and_then(|window| {
                    application_name_for_id(&catalog_entries, &window.app_id)
                        .map(str::to_owned)
                        .or_else(|| Some(window.app_id.clone()))
                })
                .unwrap_or_else(|| "Desktop".to_owned());
            active_app_for_updates.set_text(&label);
            active_app_for_updates.set_tooltip_text(Some(&format!(
                "Active application: {label}. Veyra does not provide global app menus."
            )));
        }
        gtk::glib::ControlFlow::Continue
    });

    let (status_sender, status_receiver) = mpsc::channel();
    let _status_monitor = spawn_status_monitor(status_sender, read_system_status);
    let network_for_tick = network.clone();
    let audio_for_tick = audio.clone();
    let battery_for_tick = battery.clone();
    let resources_for_tick = resources.clone();
    gtk::glib::timeout_add_local(Duration::from_millis(500), move || {
        let mut latest = None;
        while let Ok(status) = status_receiver.try_recv() {
            latest = Some(status);
        }
        if let Some(status) = latest {
            network_for_tick.set_label(&status.network);
            audio_for_tick.set_label(&status.audio);
            battery_for_tick.set_label(&status.battery);
            resources_for_tick.set_label(&status.resources);
        }
        gtk::glib::ControlFlow::Continue
    });

    let clock_for_tick = clock_label.clone();
    let clock_format = Cell::new(settings.clock_format);
    gtk::glib::timeout_add_seconds_local(30, move || {
        update_clock(&clock_for_tick, clock_format.get());
        gtk::glib::ControlFlow::Continue
    });

    if first_activation {
        let clock_for_settings = clock_label.clone();
        let clock_format_for_settings = clock_format.clone();
        let resources_for_settings = resources.clone();
        watch_settings(application, move |settings: DesktopSettings| {
            clock_format_for_settings.set(settings.clock_format);
            update_clock(&clock_for_settings, settings.clock_format);
            resources_for_settings.set_visible(settings.show_resource_summary);
        });
    } else {
        // Apply the shared theme to this GTK process even if it was activated
        // again after a previous shell window was closed.
        watch_settings(application, |_| {});
    }

    window.set_child(Some(&bar));
    window.present();
}

fn append_menu_action(menu: &GtkBox, label: &str, program: &str) {
    let button = Button::with_label(label);
    button.set_halign(gtk::Align::Fill);
    button.set_sensitive(command_available(program));
    button.set_tooltip_text(Some(&format!("Open {label}")));
    let program = program.to_owned();
    button.connect_clicked(move |_| launch(&program));
    menu.append(&button);
}
