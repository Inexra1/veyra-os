use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, Grid, Label,
    Orientation, ProgressBar, ResponseType,
};
use std::cell::Cell;
use std::fs;
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

const APP_ID: &str = "org.veyra.Monitor";

#[derive(Clone, Debug, Default, PartialEq)]
struct Metrics {
    cpu_percent: Option<f64>,
    memory_used_kib: Option<u64>,
    memory_total_kib: Option<u64>,
    load_average: Option<String>,
    uptime: Option<String>,
    process_count: usize,
}

fn cpu_counters(contents: &str) -> Option<(u64, u64)> {
    let line = contents.lines().next()?;
    let mut values = line.split_whitespace();
    if values.next()? != "cpu" {
        return None;
    }
    let counters = values
        .take(8)
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if counters.len() < 4 {
        return None;
    }
    let total = counters.iter().sum();
    let idle = counters[3] + counters.get(4).copied().unwrap_or(0);
    Some((total, idle))
}

fn cpu_usage(previous: Option<(u64, u64)>, current: Option<(u64, u64)>) -> Option<f64> {
    let (old_total, old_idle) = previous?;
    let (new_total, new_idle) = current?;
    let total_delta = new_total.checked_sub(old_total)?;
    let idle_delta = new_idle.checked_sub(old_idle)?;
    if total_delta == 0 || idle_delta > total_delta {
        return None;
    }
    Some((total_delta - idle_delta) as f64 * 100.0 / total_delta as f64)
}

fn memory_values(contents: &str) -> (Option<u64>, Option<u64>) {
    let mut total = None;
    let mut available = None;
    for line in contents.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let number = value
            .split_whitespace()
            .next()
            .and_then(|part| part.parse().ok());
        match key {
            "MemTotal" => total = number,
            "MemAvailable" => available = number,
            _ => {}
        }
    }
    match (total, available) {
        (Some(total), Some(available)) if available <= total => {
            (Some(total - available), Some(total))
        }
        _ => (None, total),
    }
}

fn count_processes() -> usize {
    fs::read_dir("/proc")
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.file_name().to_string_lossy().parse::<u32>().is_ok())
                .count()
        })
        .unwrap_or(0)
}

fn format_uptime(contents: &str) -> Option<String> {
    let seconds = contents.split_whitespace().next()?.parse::<u64>().ok()?;
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    Some(if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else {
        format!("{hours}h {minutes}m")
    })
}

fn read_metrics(previous_cpu: Option<(u64, u64)>) -> (Metrics, Option<(u64, u64)>) {
    let cpu_text = fs::read_to_string("/proc/stat").unwrap_or_default();
    let current_cpu = cpu_counters(&cpu_text);
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let (memory_used_kib, memory_total_kib) = memory_values(&meminfo);
    let load_average = fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|text| text.split_whitespace().next().map(str::to_owned));
    let uptime = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|text| format_uptime(&text));
    (
        Metrics {
            cpu_percent: cpu_usage(previous_cpu, current_cpu),
            memory_used_kib,
            memory_total_kib,
            load_average,
            uptime,
            process_count: count_processes(),
        },
        current_cpu,
    )
}

fn gib(kib: u64) -> f64 {
    kib as f64 / 1_048_576.0
}

fn main() {
    let application = Application::builder().application_id(APP_ID).build();
    application.connect_activate(build_window);
    application.run();
}

fn build_window(application: &Application) {
    let window = ApplicationWindow::builder()
        .application(application)
        .title("Veyra System Monitor")
        .default_width(620)
        .default_height(500)
        .resizable(true)
        .build();

    let page = GtkBox::new(Orientation::Vertical, 16);
    page.set_margin_top(24);
    page.set_margin_bottom(24);
    page.set_margin_start(26);
    page.set_margin_end(26);

    let heading = Label::new(Some("System Monitor"));
    heading.add_css_class("title-1");
    heading.set_halign(gtk::Align::Start);
    page.append(&heading);

    let subtitle = Label::new(Some("A small, read-only overview of system activity."));
    subtitle.add_css_class("dim-label");
    subtitle.set_halign(gtk::Align::Start);
    page.append(&subtitle);

    let grid = Grid::new();
    grid.set_row_spacing(14);
    grid.set_column_spacing(18);
    page.append(&grid);

    let cpu_value = Label::new(Some("Waiting for sample…"));
    cpu_value.set_halign(gtk::Align::Start);
    let cpu_bar = ProgressBar::new();
    cpu_bar.set_show_text(true);
    add_metric(&grid, "CPU activity", &cpu_value, &cpu_bar, 0);

    let memory_value = Label::new(Some("Memory unavailable"));
    memory_value.set_halign(gtk::Align::Start);
    let memory_bar = ProgressBar::new();
    memory_bar.set_show_text(true);
    add_metric(&grid, "Memory", &memory_value, &memory_bar, 1);

    let load_value = Label::new(Some("—"));
    load_value.set_halign(gtk::Align::Start);
    let uptime_value = Label::new(Some("—"));
    uptime_value.set_halign(gtk::Align::Start);
    let process_value = Label::new(Some("—"));
    process_value.set_halign(gtk::Align::Start);
    add_text_metric(&grid, "Load average (1 min)", &load_value, 2);
    add_text_metric(&grid, "Uptime", &uptime_value, 3);
    add_text_metric(&grid, "Processes", &process_value, 4);

    let note = Label::new(Some(
        "CPU is sampled every two seconds. Load average is not a CPU percentage. Process count includes visible /proc entries.",
    ));
    note.set_wrap(true);
    note.add_css_class("dim-label");
    note.set_halign(gtk::Align::Start);
    page.append(&note);

    let separator = gtk::Separator::new(Orientation::Horizontal);
    page.append(&separator);
    let power_heading = Label::new(Some("Power"));
    power_heading.add_css_class("title-2");
    power_heading.set_halign(gtk::Align::Start);
    page.append(&power_heading);

    let power_row = GtkBox::new(Orientation::Horizontal, 10);
    for (label, action, prompt) in [
        ("Suspend", "suspend", "Suspend this computer?"),
        ("Restart", "reboot", "Restart this computer?"),
        ("Shut down", "poweroff", "Shut down this computer?"),
    ] {
        let button = Button::with_label(label);
        button.connect_clicked({
            let window = window.clone();
            move |_| confirm_power_action(&window, action, prompt)
        });
        power_row.append(&button);
    }
    page.append(&power_row);

    let cpu_state = Rc::new(Cell::new(None));
    let cpu_for_tick = cpu_state.clone();
    let cpu_value_tick = cpu_value.clone();
    let cpu_bar_tick = cpu_bar.clone();
    let memory_value_tick = memory_value.clone();
    let memory_bar_tick = memory_bar.clone();
    let load_value_tick = load_value.clone();
    let uptime_value_tick = uptime_value.clone();
    let process_value_tick = process_value.clone();

    gtk::glib::timeout_add_seconds_local(2, move || {
        let (metrics, current_cpu) = read_metrics(cpu_for_tick.get());
        cpu_for_tick.set(current_cpu);

        if let Some(cpu) = metrics.cpu_percent {
            cpu_value_tick.set_text(&format!("{cpu:.1}%"));
            cpu_bar_tick.set_fraction((cpu / 100.0).clamp(0.0, 1.0));
            cpu_bar_tick.set_text(Some(&format!("{cpu:.0}%")));
        } else {
            cpu_value_tick.set_text("Sampling…");
            cpu_bar_tick.set_fraction(0.0);
            cpu_bar_tick.set_text(Some("—"));
        }

        if let (Some(used), Some(total)) = (metrics.memory_used_kib, metrics.memory_total_kib) {
            let fraction = if total == 0 {
                0.0
            } else {
                used as f64 / total as f64
            };
            memory_value_tick.set_text(&format!("{:.2} / {:.2} GiB", gib(used), gib(total)));
            memory_bar_tick.set_fraction(fraction.clamp(0.0, 1.0));
            memory_bar_tick.set_text(Some(&format!("{:.0}%", fraction * 100.0)));
        } else {
            memory_value_tick.set_text("Unavailable");
            memory_bar_tick.set_fraction(0.0);
            memory_bar_tick.set_text(Some("—"));
        }

        load_value_tick.set_text(metrics.load_average.as_deref().unwrap_or("Unavailable"));
        uptime_value_tick.set_text(metrics.uptime.as_deref().unwrap_or("Unavailable"));
        process_value_tick.set_text(&metrics.process_count.to_string());
        gtk::glib::ControlFlow::Continue
    });

    window.set_child(Some(&page));
    window.present();
}

fn add_metric(grid: &Grid, title: &str, value: &Label, bar: &ProgressBar, row: i32) {
    let heading = Label::new(Some(title));
    heading.set_halign(gtk::Align::Start);
    grid.attach(&heading, 0, row, 1, 1);
    grid.attach(value, 1, row, 1, 1);
    grid.attach(bar, 0, row + 1, 2, 1);
}

fn add_text_metric(grid: &Grid, title: &str, value: &Label, row: i32) {
    let heading = Label::new(Some(title));
    heading.set_halign(gtk::Align::Start);
    grid.attach(&heading, 0, row, 1, 1);
    grid.attach(value, 1, row, 1, 1);
}

fn confirm_power_action(parent: &ApplicationWindow, action: &'static str, prompt: &'static str) {
    let dialog = gtk::Dialog::builder()
        .transient_for(parent)
        .modal(true)
        .title("Confirm power action")
        .build();
    let content = dialog.content_area();
    let message = Label::new(Some(prompt));
    message.set_margin_top(18);
    message.set_margin_bottom(8);
    message.set_margin_start(18);
    message.set_margin_end(18);
    content.append(&message);
    let warning = Label::new(Some("Save your work before continuing."));
    warning.add_css_class("dim-label");
    warning.set_margin_bottom(18);
    warning.set_margin_start(18);
    warning.set_margin_end(18);
    content.append(&warning);
    dialog.add_button("Cancel", ResponseType::Cancel);
    dialog.add_button("Continue", ResponseType::Accept);
    dialog.connect_response(move |dialog, response| {
        dialog.close();
        if response == ResponseType::Accept {
            let _ = Command::new("systemctl").arg(action).spawn();
        }
    });
    dialog.present();
}

#[cfg(test)]
mod tests {
    use super::{cpu_counters, cpu_usage, format_uptime, memory_values};

    #[test]
    fn cpu_counters_read_total_and_idle() {
        assert_eq!(cpu_counters("cpu 10 2 3 40 5 0 0 0"), Some((60, 45)));
    }

    #[test]
    fn cpu_usage_uses_two_samples() {
        assert_eq!(cpu_usage(Some((100, 70)), Some((150, 90))), Some(60.0));
    }

    #[test]
    fn memory_uses_available_memory() {
        assert_eq!(
            memory_values("MemTotal: 4096 kB\nMemAvailable: 1024 kB\n"),
            (Some(3072), Some(4096))
        );
    }

    #[test]
    fn uptime_is_human_readable() {
        assert_eq!(
            format_uptime("90061.00 12345.00"),
            Some("1d 1h 1m".to_owned())
        );
    }
}
