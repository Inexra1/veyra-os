use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, ComboBoxText, Label,
    Orientation, ScrolledWindow,
};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use veyra_settings_core::{EffectLevel, MotionProfile, MotionSettings};
use veyra_shell_core::{parse_dock_pins, DockItem};

const APP_ID: &str = "org.veyra.Settings";

fn settings_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("veyra").join("settings.toml")
}

fn load_settings() -> MotionSettings {
    fs::read_to_string(settings_path())
        .ok()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_settings(settings: &MotionSettings) {
    let path = settings_path();
    let Some(parent) = path.parent() else {
        eprintln!("Veyra Settings: invalid settings directory");
        return;
    };
    if let Err(error) = fs::create_dir_all(parent) {
        eprintln!("Veyra Settings: could not create settings directory: {error}");
        return;
    }
    match toml::to_string_pretty(settings) {
        Ok(contents) => {
            if let Err(error) = fs::write(path, contents) {
                eprintln!("Veyra Settings: could not save preferences: {error}");
            }
        }
        Err(error) => eprintln!("Veyra Settings: could not encode preferences: {error}"),
    }
}


fn dock_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("veyra").join("dock.conf")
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
        .map(|item| format!("{}|{}\\n", item.desktop_id, item.label))
        .collect::<String>();
    let temporary = path.with_extension("conf.tmp");
    if let Err(error) = fs::write(&temporary, contents) {
        eprintln!("Veyra Settings: could not write dock configuration: {error}");
        return;
    }
    if let Err(error) = fs::rename(&temporary, &path) {
        let _ = fs::remove_file(&temporary);
        eprintln!("Veyra Settings: could not replace dock configuration: {error}");
    }
}

fn main() {
    let application = Application::builder().application_id(APP_ID).build();
    application.connect_activate(build_window);
    application.run();
}

fn build_window(application: &Application) {
    let settings = Rc::new(RefCell::new(load_settings()));
    let window = ApplicationWindow::builder()
        .application(application)
        .title("Veyra Settings")
        .default_width(720)
        .default_height(760)
        .resizable(true)
        .build();

    let page = GtkBox::new(Orientation::Vertical, 16);
    page.set_margin_top(24);
    page.set_margin_bottom(24);
    page.set_margin_start(26);
    page.set_margin_end(26);

    let heading = Label::new(Some("Appearance & Motion"));
    heading.add_css_class("title-1");
    heading.set_halign(gtk::Align::Start);
    page.append(&heading);

    let intro = Label::new(Some(
        "Shape the look and movement of your Veyra desktop. Choose a preset, then adjust individual effects.",
    ));
    intro.set_wrap(true);
    intro.set_halign(gtk::Align::Start);
    intro.add_css_class("dim-label");
    page.append(&intro);

    let profile_label = Label::new(Some("Motion profile"));
    profile_label.set_halign(gtk::Align::Start);
    page.append(&profile_label);
    let profile = ComboBoxText::new();
    profile.append(Some("subtle"), "Subtle — minimal movement");
    profile.append(Some("balanced"), "Balanced — gentle transitions");
    profile.append(Some("expressive"), "Expressive — more visual movement");
    profile.append(Some("custom"), "Custom — individual choices");
    profile.set_active_id(Some(profile_id(settings.borrow().profile)));
    page.append(&profile);

    let reduce = CheckButton::with_label("Reduce motion");
    reduce.set_active(settings.borrow().reduce_motion);
    page.append(&reduce);
    let reduce_help = Label::new(Some(
        "Overrides decorative transitions, dock magnification and animated wallpaper without erasing your saved choices.",
    ));
    reduce_help.set_wrap(true);
    reduce_help.set_halign(gtk::Align::Start);
    reduce_help.add_css_class("dim-label");
    page.append(&reduce_help);

    let separator = gtk::Separator::new(Orientation::Horizontal);
    page.append(&separator);
    let effects_heading = Label::new(Some("Individual effects"));
    effects_heading.add_css_class("title-2");
    effects_heading.set_halign(gtk::Align::Start);
    page.append(&effects_heading);

    add_effect(
        &page,
        &settings,
        "Window transitions",
        "Brief movement when windows open or close. Performance impact: Low.",
        |s| s.window_open_close != EffectLevel::Off,
        |s, on| s.window_open_close = level(on),
    );
    add_effect(
        &page,
        &settings,
        "Minimize and restore",
        "Adds a short transition when a window is minimized or restored. Performance impact: Low.",
        |s| s.minimize_restore != EffectLevel::Off,
        |s, on| s.minimize_restore = level(on),
    );
    add_effect(
        &page,
        &settings,
        "Workspace transitions",
        "Visual movement when changing virtual desktops. Performance impact: Moderate.",
        |s| s.workspace_transition != EffectLevel::Off,
        |s, on| s.workspace_transition = level(on),
    );
    add_effect(
        &page,
        &settings,
        "Dock magnification",
        "Enlarges dock items near the pointer. Performance impact: Moderate.",
        |s| s.dock_magnification != EffectLevel::Off,
        |s, on| s.dock_magnification = level(on),
    );
    add_effect(
        &page,
        &settings,
        "Button feedback",
        "A brief highlight when controls are used. Performance impact: Very low.",
        |s| s.button_feedback != EffectLevel::Off,
        |s, on| s.button_feedback = level(on),
    );
    add_effect(
        &page,
        &settings,
        "Transparency",
        "Lets desktop surfaces show some content behind them. Performance impact: Moderate.",
        |s| s.transparency != EffectLevel::Off,
        |s, on| s.transparency = level(on),
    );
    add_effect(
        &page,
        &settings,
        "Background blur",
        "Softens content behind translucent surfaces. Performance impact: High.",
        |s| s.background_blur != EffectLevel::Off,
        |s, on| s.background_blur = level(on),
    );
    add_effect(
        &page,
        &settings,
        "Window shadows",
        "Adds subtle depth around windows. Performance impact: Low.",
        |s| s.window_shadows != EffectLevel::Off,
        |s, on| s.window_shadows = level(on),
    );
    add_effect(
        &page,
        &settings,
        "Animated wallpaper",
        "Continuously changes the desktop background. Performance impact: High.",
        |s| s.animated_wallpaper,
        |s, on| s.animated_wallpaper = on,
    );


    let dock_separator = gtk::Separator::new(Orientation::Horizontal);
    page.append(&dock_separator);
    let dock_heading = Label::new(Some("Dock"));
    dock_heading.add_css_class("title-2");
    dock_heading.set_halign(gtk::Align::Start);
    page.append(&dock_heading);
    let dock_help = Label::new(Some(
        "Choose which built-in Veyra dock shortcuts stay pinned. Changes are saved for this user.",
    ));
    dock_help.set_wrap(true);
    dock_help.set_halign(gtk::Align::Start);
    dock_help.add_css_class("dim-label");
    page.append(&dock_help);

    let dock_pins = Rc::new(RefCell::new(load_dock_pins()));
    for (desktop_id, label) in [
        ("veyra-launcher.desktop", "Apps"),
        ("pcmanfm.desktop", "Files"),
        ("foot.desktop", "Terminal"),
        ("org.veyra.Settings.desktop", "Settings"),
    ] {
        let toggle = CheckButton::with_label(label);
        toggle.set_active(
            dock_pins
                .borrow()
                .iter()
                .any(|item| item.desktop_id == desktop_id),
        );
        let pins_for_toggle = Rc::clone(&dock_pins);
        toggle.connect_toggled(move |button| {
            let mut pins = pins_for_toggle.borrow_mut();
            if button.is_active() {
                if !pins.iter().any(|item| item.desktop_id == desktop_id) {
                    pins.push(DockItem {
                        desktop_id: desktop_id.to_owned(),
                        label: label.to_owned(),
                        pinned: true,
                        running: false,
                    });
                }
            } else {
                pins.retain(|item| item.desktop_id != desktop_id);
            }
            save_dock_pins(&pins);
        });
        page.append(&toggle);
    }

    let note = Label::new(Some(
        "Preferences are saved per user in ~/.config/veyra/settings.toml. Applying them to the compositor and dock is a separate integration step and is not active yet.",
    ));
    note.set_wrap(true);
    note.set_halign(gtk::Align::Start);
    note.add_css_class("dim-label");
    page.append(&note);

    let restore = Button::with_label("Restore performance defaults");
    let app = application.clone();
    let window_for_restore = window.clone();
    let settings_for_restore = Rc::clone(&settings);
    restore.connect_clicked(move |_| {
        *settings_for_restore.borrow_mut() = MotionSettings::default();
        save_settings(&settings_for_restore.borrow());
        window_for_restore.close();
        build_window(&app);
    });
    page.append(&restore);

    let settings_for_profile = Rc::clone(&settings);
    let window_for_profile = window.clone();
    let app_for_profile = application.clone();
    profile.connect_changed(move |combo| {
        let Some(id) = combo.active_id() else {
            return;
        };
        let selected = match id.as_str() {
            "balanced" => MotionProfile::Balanced,
            "expressive" => MotionProfile::Expressive,
            "custom" => MotionProfile::Custom,
            _ => MotionProfile::Subtle,
        };
        if selected == MotionProfile::Custom {
            settings_for_profile.borrow_mut().mark_custom();
        } else {
            let reduce_motion = settings_for_profile.borrow().reduce_motion;
            let mut next = MotionSettings::for_profile(selected);
            next.reduce_motion = reduce_motion;
            *settings_for_profile.borrow_mut() = next;
        }
        save_settings(&settings_for_profile.borrow());
        window_for_profile.close();
        build_window(&app_for_profile);
    });

    let settings_for_reduce = Rc::clone(&settings);
    reduce.connect_toggled(move |button| {
        settings_for_reduce.borrow_mut().reduce_motion = button.is_active();
        save_settings(&settings_for_reduce.borrow());
    });

    let scroll = ScrolledWindow::builder()
        .child(&page)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build();
    window.set_child(Some(&scroll));
    window.present();
}

fn profile_id(profile: MotionProfile) -> &'static str {
    match profile {
        MotionProfile::Subtle => "subtle",
        MotionProfile::Balanced => "balanced",
        MotionProfile::Expressive => "expressive",
        MotionProfile::Custom => "custom",
    }
}

fn level(enabled: bool) -> EffectLevel {
    if enabled {
        EffectLevel::Subtle
    } else {
        EffectLevel::Off
    }
}

fn add_effect(
    page: &GtkBox,
    settings: &Rc<RefCell<MotionSettings>>,
    title: &str,
    description: &str,
    is_enabled: impl Fn(&MotionSettings) -> bool,
    update: impl Fn(&mut MotionSettings, bool) + 'static,
) {
    let row = GtkBox::new(Orientation::Horizontal, 12);
    let text_column = GtkBox::new(Orientation::Vertical, 4);
    let heading = Label::new(Some(title));
    heading.set_halign(gtk::Align::Start);
    heading.add_css_class("heading");
    let detail = Label::new(Some(description));
    detail.set_wrap(true);
    detail.set_halign(gtk::Align::Start);
    detail.add_css_class("dim-label");
    text_column.append(&heading);
    text_column.append(&detail);
    text_column.set_hexpand(true);

    let toggle = CheckButton::new();
    toggle.set_valign(gtk::Align::Center);
    toggle.set_active(is_enabled(&settings.borrow()));
    let settings_for_toggle = Rc::clone(settings);
    toggle.connect_toggled(move |button| {
        let mut current = settings_for_toggle.borrow_mut();
        update(&mut current, button.is_active());
        current.mark_custom();
        save_settings(&current);
    });

    row.append(&text_column);
    row.append(&toggle);
    page.append(&row);
    page.append(&gtk::Separator::new(Orientation::Horizontal));
}
