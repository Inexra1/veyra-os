use gtk::prelude::*;
use gtk::{
    gdk, Application, ApplicationWindow, Box as GtkBox, Entry, Label, ListBox, ListBoxRow,
    Orientation, ScrolledWindow,
};
use std::rc::Rc;
use veyra_launcher_core::{search_apps, AppCatalog};

const APP_ID: &str = "org.veyra.Launcher";

fn main() {
    let application = Application::builder().application_id(APP_ID).build();
    application.connect_activate(build_window);
    application.run();
}

fn build_window(application: &Application) {
    let Some(catalog) = AppCatalog::load() else {
        eprintln!("Veyra Launcher: unable to read the desktop application catalog.");
        return;
    };
    let catalog = Rc::new(catalog);
    let window = ApplicationWindow::builder()
        .application(application)
        .title("Veyra Applications")
        .default_width(560)
        .default_height(620)
        .resizable(true)
        .build();

    let content = GtkBox::new(Orientation::Vertical, 12);
    content.set_margin_top(20);
    content.set_margin_bottom(16);
    content.set_margin_start(18);
    content.set_margin_end(18);

    let heading = Label::new(Some("Applications"));
    heading.add_css_class("title-1");
    heading.set_halign(gtk::Align::Start);
    content.append(&heading);

    let search = Entry::builder()
        .placeholder_text("Search applications")
        .hexpand(true)
        .build();
    search.set_icon_from_icon_name(
        gtk::EntryIconPosition::Primary,
        Some("system-search-symbolic"),
    );
    content.append(&search);

    let list = ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::Single);
    list.add_css_class("boxed-list");
    let scroll = ScrolledWindow::builder().vexpand(true).child(&list).build();
    content.append(&scroll);

    let catalog_for_search = Rc::clone(&catalog);
    let list_for_search = list.clone();
    search.connect_changed(move |entry| {
        populate_list(&list_for_search, &catalog_for_search, &entry.text());
    });

    let catalog_for_launch = Rc::clone(&catalog);
    list.connect_row_activated(move |_, row| {
        let row_name = row.widget_name();
        if let Some(id) = row_name.strip_prefix("app:") {
            if !catalog_for_launch.launch(id) {
                eprintln!("Veyra Launcher: could not launch {id}");
            }
        }
    });

    populate_list(&list, &catalog, "");
    window.set_child(Some(&content));

    let provider = gtk::CssProvider::new();
    provider.load_from_data(
        ".title-1 { font-weight: 700; } \\
         entry { min-height: 38px; border-radius: 12px; } \\
         row { padding: 8px 10px; border-radius: 10px; } \\
         row:hover { background: alpha(@accent_bg_color, 0.12); }",
    );
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    window.present();
}

fn populate_list(list: &ListBox, catalog: &AppCatalog, query: &str) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    let apps = catalog.entries();
    for app in search_apps(&apps, query) {
        let row = ListBoxRow::new();
        row.set_widget_name(&format!("app:{}", app.desktop_id));

        let line = GtkBox::new(Orientation::Horizontal, 12);
        let mark = Label::new(Some("◇"));
        mark.add_css_class("title-2");
        mark.set_width_chars(3);
        let name = Label::new(Some(&app.name));
        name.set_halign(gtk::Align::Start);
        name.set_hexpand(true);
        let hint = Label::new(Some("Open"));
        hint.add_css_class("dim-label");

        line.append(&mark);
        line.append(&name);
        line.append(&hint);
        row.set_child(Some(&line));
        list.append(&row);
    }
}
