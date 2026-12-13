use gtk::prelude::*;
use gtk::{Application, Box as GtkBox, Button, Label, Orientation, Separator};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;
use veyra_appearance::{config_dir, load_settings, watch_settings, DockDensity};
use veyra_launcher_core::{AppCatalog, AppEntry};
use veyra_shell::{
    activate_application, configure_dock, shell_window, spawn_toplevel_monitor, RunningWindow,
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

fn user_pin_file() -> PathBuf {
    config_dir().join("dock.conf")
}

fn load_dock_pins() -> Vec<DockItem> {
    let contents = fs::read_to_string(user_pin_file()).unwrap_or_else(|_| DEFAULT_PINS.to_owned());
    parse_dock_pins(&contents)
}

fn build_dock(application: &Application) {
    let settings = Rc::new(RefCell::new(load_settings()));
    let window = shell_window(application, "Veyra Dock", 440, 82);
    configure_dock(&window);

    let dock = GtkBox::new(Orientation::Horizontal, 8);
    dock.add_css_class("veyra-surface");
    dock.set_halign(gtk::Align::Center);
    dock.set_valign(gtk::Align::Center);
    dock.set_margin_start(8);
    dock.set_margin_end(8);
    dock.set_margin_top(6);
    dock.set_margin_bottom(6);

    let catalog = AppCatalog::load().map(|catalog| Rc::new(RefCell::new(catalog)));
    let Some(catalog) = catalog else {
        eprintln!("Veyra Dock: application catalog unavailable; showing no launch targets");
        window.set_child(Some(&dock));
        window.present();
        return;
    };
    let pinned = Rc::new(RefCell::new(load_dock_pins()));
    let windows = Rc::new(RefCell::new(Vec::<RunningWindow>::new()));
    render_items(
        &dock,
        &pinned.borrow(),
        &windows.borrow(),
        &catalog,
        settings.borrow().dock_density,
    );

    window.set_child(Some(&dock));
    window.present();

    let (sender, receiver) = mpsc::channel();
    let _monitor = spawn_toplevel_monitor(sender);

    let dock_for_windows = dock.clone();
    let pinned_for_windows = Rc::clone(&pinned);
    let windows_for_updates = Rc::clone(&windows);
    let catalog_for_windows = Rc::clone(&catalog);
    let settings_for_windows = Rc::clone(&settings);
    gtk::glib::timeout_add_local(Duration::from_millis(500), move || {
        let mut latest = None;
        while let Ok(snapshot) = receiver.try_recv() {
            latest = Some(snapshot);
        }
        if let Some(snapshot) = latest {
            *windows_for_updates.borrow_mut() = snapshot;
            render_items(
                &dock_for_windows,
                &pinned_for_windows.borrow(),
                &windows_for_updates.borrow(),
                &catalog_for_windows,
                settings_for_windows.borrow().dock_density,
            );
        }
        gtk::glib::ControlFlow::Continue
    });

    let dock_for_settings = dock.clone();
    let pinned_for_settings = Rc::clone(&pinned);
    let windows_for_settings = Rc::clone(&windows);
    let catalog_for_settings = Rc::clone(&catalog);
    let settings_for_updates = Rc::clone(&settings);
    watch_settings(application, move |updated| {
        *settings_for_updates.borrow_mut() = updated;
        render_items(
            &dock_for_settings,
            &pinned_for_settings.borrow(),
            &windows_for_settings.borrow(),
            &catalog_for_settings,
            updated.dock_density,
        );
    });

    let pin_path = user_pin_file();
    if let Some(parent) = pin_path.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            eprintln!("Veyra Dock: could not create pin directory: {error}");
        } else if let Some(monitor) = gtk::gio::File::for_path(parent)
            .monitor_directory(
                gtk::gio::FileMonitorFlags::WATCH_MOVES,
                None::<&gtk::gio::Cancellable>,
            )
            .ok()
        {
            let dock_for_pins = dock.clone();
            let pinned_for_events = Rc::clone(&pinned);
            let windows_for_pins = Rc::clone(&windows);
            let catalog_for_pins = Rc::clone(&catalog);
            let settings_for_pins = Rc::clone(&settings);
            let pin_path_for_events = pin_path.clone();
            monitor.connect_changed(move |_, file, other_file, _| {
                let is_pin_file_event = file.path().as_deref()
                    == Some(pin_path_for_events.as_path())
                    || other_file.and_then(|other| other.path()).as_deref()
                        == Some(pin_path_for_events.as_path());
                if !is_pin_file_event {
                    return;
                }
                *pinned_for_events.borrow_mut() = load_dock_pins();
                catalog_for_pins.borrow_mut().refresh();
                render_items(
                    &dock_for_pins,
                    &pinned_for_events.borrow(),
                    &windows_for_pins.borrow(),
                    &catalog_for_pins,
                    settings_for_pins.borrow().dock_density,
                );
            });
            let monitor_for_shutdown = monitor.clone();
            application.connect_shutdown(move |_| {
                monitor_for_shutdown.cancel();
            });
        }
    }
}

fn render_items(
    dock: &GtkBox,
    pinned: &[DockItem],
    windows: &[RunningWindow],
    catalog: &Rc<RefCell<AppCatalog>>,
    density: DockDensity,
) {
    while let Some(child) = dock.first_child() {
        dock.remove(&child);
    }
    if density == DockDensity::Compact {
        dock.add_css_class("veyra-dock-compact");
    } else {
        dock.remove_css_class("veyra-dock-compact");
    }

    let running_app_ids: Vec<String> = windows.iter().map(|window| window.app_id.clone()).collect();
    let running = running_dock_entries(pinned, &running_app_ids);
    let mut items = visible_dock_items(pinned, &running);
    let launcher_id = "veyra-launcher.desktop";
    if !items.iter().any(|item| item.desktop_id == launcher_id) {
        items.insert(
            0,
            DockItem {
                desktop_id: launcher_id.to_owned(),
                label: "Apps".to_owned(),
                pinned: false,
                running: false,
            },
        );
    }

    let launcher = items
        .iter()
        .find(|item| item.desktop_id == launcher_id)
        .cloned();
    if let Some(item) = launcher {
        if let Some(app) = find_app(catalog, &item.desktop_id) {
            append_app_button(dock, &item, app, catalog);
        }
        dock.append(&Separator::new(Orientation::Vertical));
    }

    for item in items
        .into_iter()
        .filter(|item| item.desktop_id != launcher_id)
    {
        let Some(app) = find_app(catalog, &item.desktop_id) else {
            continue;
        };
        append_app_button(dock, &item, app, catalog);
    }
}

fn find_app(catalog: &Rc<RefCell<AppCatalog>>, desktop_id: &str) -> Option<AppEntry> {
    catalog
        .borrow()
        .entries()
        .into_iter()
        .find(|app| app.desktop_id == desktop_id)
}

fn append_app_button(
    dock: &GtkBox,
    item: &DockItem,
    app: AppEntry,
    catalog: &Rc<RefCell<AppCatalog>>,
) {
    let glyph = match item.desktop_id.as_str() {
        "veyra-launcher.desktop" => "◇",
        "pcmanfm.desktop" => "▱",
        "foot.desktop" => "⌁",
        "org.veyra.Settings.desktop" => "✳",
        "ai.storyteller.wordcraft.desktop" => "W",
        "ai.storyteller.gridcraft.desktop" => "G",
        "ai.storyteller.deckcraft.desktop" => "D",
        "bluej.desktop" => "J",
        "brave-browser.desktop" => "B",
        _ => "·",
    };
    let button = Button::new();
    button.add_css_class("veyra-dock-item");
    button.set_focusable(true);
    button.set_tooltip_text(Some(&format!(
        "{}{} — Tab to focus, Enter or Space to open",
        app.name,
        if item.running { " (running)" } else { "" }
    )));
    let content = GtkBox::new(Orientation::Vertical, 2);
    content.set_halign(gtk::Align::Center);
    let icon = Label::new(Some(glyph));
    icon.add_css_class("veyra-dock-glyph");
    let caption_text = if item.running {
        format!("{} •", item.label)
    } else {
        item.label.clone()
    };
    let caption = Label::new(Some(&caption_text));
    caption.add_css_class("veyra-dock-label");
    content.append(&icon);
    content.append(&caption);
    button.set_child(Some(&content));

    let desktop_id = item.desktop_id.clone();
    let running = item.running;
    let app_id = wayland_app_id_for_dock_entry(&desktop_id).map(str::to_owned);
    button.connect_clicked({
        let catalog = Rc::clone(catalog);
        let desktop_id = desktop_id.clone();
        move |_| {
            if running {
                if let Some(app_id) = app_id.clone() {
                    let (sender, receiver) = mpsc::channel();
                    let worker = std::thread::Builder::new()
                        .name("veyra-dock-activate".to_owned())
                        .spawn(move || {
                            let _ = sender.send(activate_application(&app_id));
                        });
                    if worker.is_ok() {
                        let catalog_for_fallback = Rc::clone(&catalog);
                        let desktop_id_for_fallback = desktop_id.clone();
                        let mut polls = 0;
                        gtk::glib::timeout_add_local(Duration::from_millis(50), move || {
                            polls += 1;
                            match receiver.try_recv() {
                                Ok(true) => gtk::glib::ControlFlow::Break,
                                Ok(false) | Err(mpsc::TryRecvError::Disconnected) => {
                                    launch_from_catalog(
                                        &catalog_for_fallback,
                                        &desktop_id_for_fallback,
                                    );
                                    gtk::glib::ControlFlow::Break
                                }
                                Err(mpsc::TryRecvError::Empty) if polls < 20 => {
                                    gtk::glib::ControlFlow::Continue
                                }
                                Err(mpsc::TryRecvError::Empty) => {
                                    eprintln!(
                                        "Veyra Dock: activation check timed out for {desktop_id_for_fallback}; not starting another instance"
                                    );
                                    gtk::glib::ControlFlow::Break
                                }
                            }
                        });
                        return;
                    }
                }
            }
            launch_from_catalog(&catalog, &desktop_id);
        }
    });
    dock.append(&button);
}

fn launch_from_catalog(catalog: &Rc<RefCell<AppCatalog>>, desktop_id: &str) {
    if !catalog.borrow().launch(desktop_id) {
        eprintln!("Veyra Dock: could not launch {desktop_id}");
    }
}
