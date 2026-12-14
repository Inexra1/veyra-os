use gtk::prelude::*;
use std::cell::Cell;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, DropDown, Grid, Label, Orientation,
    ProgressBar, ResponseType, SearchEntry,
};
use std::fs;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::thread;
use std::time::{Duration, Instant};
use veyra_appearance::watch_settings;

const APP_ID: &str = "org.veyra.Monitor";

#[derive(Clone, Debug, Default, PartialEq)]
struct Metrics {
    cpu_percent: Option<f64>,
    memory_used_kib: Option<u64>,
    memory_total_kib: Option<u64>,
    swap_used_kib: Option<u64>,
    swap_total_kib: Option<u64>,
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

fn swap_values(contents: &str) -> (Option<u64>, Option<u64>) {
    let mut total = None;
    let mut free = None;
    for line in contents.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let number = value
            .split_whitespace()
            .next()
            .and_then(|part| part.parse::<u64>().ok());
        match key {
            "SwapTotal" => total = number,
            "SwapFree" => free = number,
            _ => {}
        }
    }
    match (total, free) {
        (Some(total), Some(free)) if free <= total => (Some(total - free), Some(total)),
        _ => (None, total),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProcessInfo {
    pid: u32,
    name: String,
    memory_kib: u64,
}

fn filter_processes(processes: Vec<ProcessInfo>, query: &str) -> Vec<ProcessInfo> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return processes;
    }
    processes
        .into_iter()
        .filter(|process| {
            process.name.to_lowercase().contains(&query) || process.pid.to_string().contains(&query)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProcessSort {
    MemoryDescending,
    MemoryAscending,
    PidAscending,
    PidDescending,
}

impl ProcessSort {
    fn from_selected(selected: u32) -> Self {
        match selected {
            1 => Self::MemoryAscending,
            2 => Self::PidAscending,
            3 => Self::PidDescending,
            _ => Self::MemoryDescending,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::MemoryDescending => "memory_desc",
            Self::MemoryAscending => "memory_asc",
            Self::PidAscending => "pid_asc",
            Self::PidDescending => "pid_desc",
        }
    }
}

fn sort_processes(
    mut processes: Vec<ProcessInfo>,
    limit: usize,
    order: ProcessSort,
) -> Vec<ProcessInfo> {
    processes.sort_by(|a, b| match order {
        ProcessSort::MemoryDescending => b
            .memory_kib
            .cmp(&a.memory_kib)
            .then_with(|| a.pid.cmp(&b.pid)),
        ProcessSort::MemoryAscending => a
            .memory_kib
            .cmp(&b.memory_kib)
            .then_with(|| a.pid.cmp(&b.pid)),
        ProcessSort::PidAscending => a.pid.cmp(&b.pid),
        ProcessSort::PidDescending => b.pid.cmp(&a.pid),
    });
    processes.truncate(limit);
    processes
}

fn read_processes() -> (usize, Vec<ProcessInfo>) {
    let Ok(entries) = fs::read_dir("/proc") else {
        return (0, Vec::new());
    };
    let mut process_count = 0;
    let processes = entries
        .flatten()
        .filter_map(|entry| {
            let pid = entry.file_name().to_string_lossy().parse::<u32>().ok()?;
            process_count += 1;
            let status = fs::read_to_string(entry.path().join("status")).ok()?;
            let name = status
                .lines()
                .find_map(|line| line.strip_prefix("Name:"))?
                .trim()
                .to_owned();
            let memory_kib = status
                .lines()
                .find_map(|line| line.strip_prefix("VmRSS:"))
                .and_then(|value| value.split_whitespace().next())
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or(0);
            Some(ProcessInfo {
                pid,
                name,
                memory_kib,
            })
        })
        .collect::<Vec<_>>();
    (process_count, processes)
}

fn format_uptime(contents: &str) -> Option<String> {
    let seconds = contents.split_whitespace().next()?.parse::<f64>().ok()?;
    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    let seconds = seconds as u64;
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    Some(if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else {
        format!("{hours}h {minutes}m")
    })
}

#[derive(Clone, Debug)]
struct SystemSnapshot {
    metrics: Metrics,
    processes: Vec<ProcessInfo>,
    sample_duration_ms: u128,
}

fn read_snapshot(previous_cpu: Option<(u64, u64)>) -> (SystemSnapshot, Option<(u64, u64)>) {
    let started = Instant::now();
    let cpu_text = fs::read_to_string("/proc/stat").unwrap_or_default();
    let current_cpu = cpu_counters(&cpu_text);
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let (memory_used_kib, memory_total_kib) = memory_values(&meminfo);
    let (swap_used_kib, swap_total_kib) = swap_values(&meminfo);
    let load_average = fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|text| text.split_whitespace().next().map(str::to_owned));
    let uptime = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|text| format_uptime(&text));
    let (process_count, processes) = read_processes();
    (
        SystemSnapshot {
            metrics: Metrics {
                cpu_percent: cpu_usage(previous_cpu, current_cpu),
                memory_used_kib,
                memory_total_kib,
                swap_used_kib,
                swap_total_kib,
                load_average,
                uptime,
                process_count,
            },
            processes,
            sample_duration_ms: started.elapsed().as_millis(),
        },
        current_cpu,
    )
}

fn spawn_sampler() -> (Receiver<SystemSnapshot>, SyncSender<()>) {
    let (sender, receiver): (SyncSender<SystemSnapshot>, Receiver<SystemSnapshot>) =
        mpsc::sync_channel(1);
    let (stop_sender, stop_receiver) = mpsc::sync_channel(1);
    if let Err(error) = thread::Builder::new()
        .name("veyra-monitor-sampler".to_owned())
        .spawn(move || {
            let mut previous_cpu = None;
            loop {
                match stop_receiver.try_recv() {
                    Ok(()) | Err(TryRecvError::Disconnected) => break,
                    Err(TryRecvError::Empty) => {}
                }
                let (snapshot, current_cpu) = read_snapshot(previous_cpu);
                previous_cpu = current_cpu;
                match stop_receiver.try_recv() {
                    Ok(()) | Err(TryRecvError::Disconnected) => break,
                    Err(TryRecvError::Empty) => {}
                }
                match sender.try_send(snapshot) {
                    Ok(()) | Err(TrySendError::Full(_)) => {}
                    Err(TrySendError::Disconnected(_)) => break,
                }
                match stop_receiver.recv_timeout(Duration::from_secs(2)) {
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        })
    {
        eprintln!("Failed to start Monitor sampler: {error}");
    }
    (receiver, stop_sender)
}

fn gib(kib: u64) -> f64 {
    kib as f64 / 1_048_576.0
}

fn main() {
    let application = Application::builder().application_id(APP_ID).build();
    let appearance_watched = Cell::new(false);
    application.connect_activate(move |application| {
        if !appearance_watched.replace(true) {
            watch_settings(application, |_| {});
        }
        build_window(application);
    });
    application.run();
}

fn build_window(application: &Application) {
    let window = ApplicationWindow::builder()
        .application(application)
        .title("Veyra System Monitor")
        .default_width(620)
        .default_height(720)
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

    let swap_value = Label::new(Some("Swap unavailable"));
    swap_value.set_halign(gtk::Align::Start);
    let swap_bar = ProgressBar::new();
    swap_bar.set_show_text(true);
    add_metric(&grid, "Swap", &swap_value, &swap_bar, 2);

    let load_value = Label::new(Some("—"));
    load_value.set_halign(gtk::Align::Start);
    let uptime_value = Label::new(Some("—"));
    uptime_value.set_halign(gtk::Align::Start);
    let process_value = Label::new(Some("—"));
    process_value.set_halign(gtk::Align::Start);
    add_text_metric(&grid, "Load average (1 min)", &load_value, 4);
    add_text_metric(&grid, "Uptime", &uptime_value, 5);
    add_text_metric(&grid, "Processes", &process_value, 6);

    let process_heading = Label::new(Some("Processes"));
    process_heading.add_css_class("title-2");
    process_heading.set_halign(gtk::Align::Start);
    page.append(&process_heading);

    let process_controls = GtkBox::new(Orientation::Horizontal, 8);
    let process_search = SearchEntry::new();
    process_search.set_placeholder_text(Some("Filter by process name or PID"));
    process_search.set_hexpand(true);
    let process_sort = DropDown::from_strings(&[
        "Memory (high to low)",
        "Memory (low to high)",
        "PID (low to high)",
        "PID (high to low)",
    ]);
    process_sort.set_tooltip_text(Some("Sort matching processes"));
    process_controls.append(&process_search);
    process_controls.append(&process_sort);
    page.append(&process_controls);

    let process_count_value = Label::new(Some("Waiting for process sample…"));
    process_count_value.add_css_class("dim-label");
    process_count_value.set_halign(gtk::Align::Start);
    page.append(&process_count_value);

    let process_empty_value = Label::new(Some("No matching processes."));
    process_empty_value.set_halign(gtk::Align::Start);
    process_empty_value.set_visible(false);
    page.append(&process_empty_value);

    let process_rows = GtkBox::new(Orientation::Vertical, 6);
    process_rows.set_vexpand(false);
    page.append(&process_rows);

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

    let (snapshot_receiver, stop_sampler) = spawn_sampler();
    window.connect_close_request(move |_| {
        let _ = stop_sampler.try_send(());
        gtk::glib::Propagation::Proceed
    });
    let test_mode = std::env::var_os("VEYRA_MONITOR_TEST_MODE").is_some();
    let cpu_value_tick = cpu_value.clone();
    let cpu_bar_tick = cpu_bar.clone();
    let memory_value_tick = memory_value.clone();
    let memory_bar_tick = memory_bar.clone();
    let swap_value_tick = swap_value.clone();
    let swap_bar_tick = swap_bar.clone();
    let load_value_tick = load_value.clone();
    let uptime_value_tick = uptime_value.clone();
    let process_value_tick = process_value.clone();
    let process_search_tick = process_search.clone();
    let process_sort_tick = process_sort.clone();
    let process_count_tick = process_count_value.clone();
    let process_empty_tick = process_empty_value.clone();
    let process_rows_tick = process_rows.clone();
    let window_tick = window.clone();
    let mut max_ui_update_ms = 0_u128;

    gtk::glib::timeout_add_local(Duration::from_millis(100), move || {
        let snapshot = match snapshot_receiver.try_recv() {
            Ok(snapshot) => snapshot,
            Err(TryRecvError::Empty) => return gtk::glib::ControlFlow::Continue,
            Err(TryRecvError::Disconnected) => return gtk::glib::ControlFlow::Break,
        };
        let ui_update_ms = apply_snapshot(
            snapshot,
            &cpu_value_tick,
            &cpu_bar_tick,
            &memory_value_tick,
            &memory_bar_tick,
            &swap_value_tick,
            &swap_bar_tick,
            &load_value_tick,
            &uptime_value_tick,
            &process_value_tick,
            &process_search_tick,
            &process_sort_tick,
            &process_count_tick,
            &process_empty_tick,
            &process_rows_tick,
            &window_tick,
            test_mode,
        );
        max_ui_update_ms = max_ui_update_ms.max(ui_update_ms);
        if test_mode {
            println!("VEYRA_MONITOR_UI_UPDATE_MAX_MS={max_ui_update_ms}");
        }
        gtk::glib::ControlFlow::Continue
    });

    window.set_child(Some(&page));
    window.present();
    process_search.grab_focus();
}

#[allow(clippy::too_many_arguments)]
fn apply_snapshot(
    snapshot: SystemSnapshot,
    cpu_value: &Label,
    cpu_bar: &ProgressBar,
    memory_value: &Label,
    memory_bar: &ProgressBar,
    swap_value: &Label,
    swap_bar: &ProgressBar,
    load_value: &Label,
    uptime_value: &Label,
    process_value: &Label,
    process_search: &SearchEntry,
    process_sort: &DropDown,
    process_count_value: &Label,
    process_empty_value: &Label,
    process_rows: &GtkBox,
    window: &ApplicationWindow,
    test_mode: bool,
) -> u128 {
    let started = Instant::now();
    let metrics = snapshot.metrics;
    if let Some(cpu) = metrics.cpu_percent {
        cpu_value.set_text(&format!("{cpu:.1}%"));
        cpu_bar.set_fraction((cpu / 100.0).clamp(0.0, 1.0));
        cpu_bar.set_text(Some(&format!("{cpu:.0}%")));
    } else {
        cpu_value.set_text("Sampling…");
        cpu_bar.set_fraction(0.0);
        cpu_bar.set_text(Some("—"));
    }

    if let (Some(used), Some(total)) = (metrics.memory_used_kib, metrics.memory_total_kib) {
        let fraction = if total == 0 {
            0.0
        } else {
            used as f64 / total as f64
        };
        memory_value.set_text(&format!("{:.2} / {:.2} GiB", gib(used), gib(total)));
        memory_bar.set_fraction(fraction.clamp(0.0, 1.0));
        memory_bar.set_text(Some(&format!("{:.0}%", fraction * 100.0)));
    } else {
        memory_value.set_text("Unavailable");
        memory_bar.set_fraction(0.0);
        memory_bar.set_text(Some("—"));
    }

    match (metrics.swap_used_kib, metrics.swap_total_kib) {
        (Some(used), Some(total)) if total > 0 => {
            let fraction = used as f64 / total as f64;
            swap_value.set_text(&format!("{:.2} / {:.2} GiB", gib(used), gib(total)));
            swap_bar.set_fraction(fraction.clamp(0.0, 1.0));
            swap_bar.set_text(Some(&format!("{:.0}%", fraction * 100.0)));
        }
        (Some(_), Some(0)) => {
            swap_value.set_text("No swap configured");
            swap_bar.set_fraction(0.0);
            swap_bar.set_text(Some("—"));
        }
        _ => {
            swap_value.set_text("Unavailable");
            swap_bar.set_fraction(0.0);
            swap_bar.set_text(Some("—"));
        }
    }

    load_value.set_text(metrics.load_average.as_deref().unwrap_or("Unavailable"));
    uptime_value.set_text(metrics.uptime.as_deref().unwrap_or("Unavailable"));
    process_value.set_text(&metrics.process_count.to_string());

    let query = process_search.text().trim().to_lowercase();
    let order = ProcessSort::from_selected(process_sort.selected());
    let matching = filter_processes(snapshot.processes, &query);
    let matching_count = matching.len();
    let visible = sort_processes(matching, 8, order);
    process_count_value.set_text(&format!(
        "Showing {} of {matching_count} matching processes",
        visible.len()
    ));
    process_empty_value.set_visible(matching_count == 0);
    while let Some(child) = process_rows.first_child() {
        process_rows.remove(&child);
    }
    for process in &visible {
        let row = GtkBox::new(Orientation::Horizontal, 12);
        let name = Label::new(Some(&format!("{}  ({})", process.name, process.pid)));
        name.set_halign(gtk::Align::Start);
        name.set_hexpand(true);
        let memory = Label::new(Some(&format!(
            "{:.1} MiB",
            process.memory_kib as f64 / 1024.0
        )));
        memory.set_halign(gtk::Align::End);
        row.append(&name);
        row.append(&memory);
        process_rows.append(&row);
    }
    let ui_update_ms = started.elapsed().as_millis();
    if test_mode {
        let query_label = if query.is_empty() {
            "<empty>"
        } else {
            query.as_str()
        };
        let pids = visible
            .iter()
            .map(|process| process.pid.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let memory_values = visible
            .iter()
            .map(|process| process.memory_kib.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let names = visible
            .iter()
            .map(|process| process.name.as_str())
            .collect::<Vec<_>>()
            .join("|");
        println!(
            "VEYRA_MONITOR_UI_STATE query={query_label} sort={} matches={matching_count} shown={} pids={pids} memory_kib={memory_values} names={names} window_width={} window_height={}",
            order.label(),
            visible.len(),
            window.width(),
            window.height()
        );
        println!(
            "VEYRA_MONITOR_METRICS cpu_pct={} memory_used_kib={} memory_total_kib={} process_count={} sample_ms={} ui_update_ms={ui_update_ms}",
            metrics.cpu_percent.map_or_else(|| "unavailable".to_owned(), |value| format!("{value:.1}")),
            metrics.memory_used_kib.map_or_else(|| "unavailable".to_owned(), |value| value.to_string()),
            metrics.memory_total_kib.map_or_else(|| "unavailable".to_owned(), |value| value.to_string()),
            metrics.process_count,
            snapshot.sample_duration_ms,
        );
    }
    ui_update_ms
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
    use super::{
        cpu_counters, cpu_usage, filter_processes, format_uptime, memory_values, sort_processes,
        swap_values, ProcessInfo, ProcessSort,
    };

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
    fn swap_usage_is_calculated_from_total_and_free() {
        assert_eq!(
            swap_values("SwapTotal: 2048 kB\nSwapFree: 512 kB\n"),
            (Some(1536), Some(2048))
        );
    }

    #[test]
    fn zero_swap_is_reported_without_division() {
        assert_eq!(
            swap_values("SwapTotal: 0 kB\nSwapFree: 0 kB\n"),
            (Some(0), Some(0))
        );
    }

    #[test]
    fn invalid_swap_values_are_rejected() {
        assert_eq!(
            swap_values("SwapTotal: 512 kB\nSwapFree: 1024 kB\n"),
            (None, Some(512))
        );
    }

    #[test]
    fn process_sorting_prefers_highest_memory() {
        let sample = vec![
            ProcessInfo {
                pid: 22,
                name: "small".to_owned(),
                memory_kib: 100,
            },
            ProcessInfo {
                pid: 11,
                name: "large".to_owned(),
                memory_kib: 900,
            },
        ];
        let sorted = sort_processes(sample, 1, ProcessSort::MemoryDescending);
        assert_eq!(sorted.len(), 1);
        assert_eq!(sorted[0].name, "large");
    }

    #[test]
    fn process_filter_matches_names_case_insensitively_and_pids() {
        let sample = vec![
            ProcessInfo {
                pid: 1024,
                name: "FileManager".to_owned(),
                memory_kib: 100,
            },
            ProcessInfo {
                pid: 2048,
                name: "terminal".to_owned(),
                memory_kib: 200,
            },
        ];

        assert_eq!(filter_processes(sample.clone(), " file ").len(), 1);
        assert_eq!(filter_processes(sample.clone(), "204")[0].pid, 2048);
        assert_eq!(filter_processes(sample.clone(), "  ").len(), 2);
        assert!(filter_processes(sample, "missing").is_empty());
    }

    #[test]
    fn process_sorting_supports_both_memory_directions() {
        let sample = vec![
            ProcessInfo {
                pid: 22,
                name: "second".to_owned(),
                memory_kib: 800,
            },
            ProcessInfo {
                pid: 11,
                name: "first".to_owned(),
                memory_kib: 100,
            },
        ];
        let descending = sort_processes(sample.clone(), 8, ProcessSort::MemoryDescending);
        let ascending = sort_processes(sample, 8, ProcessSort::MemoryAscending);
        assert_eq!(descending[0].memory_kib, 800);
        assert_eq!(ascending[0].memory_kib, 100);
    }

    #[test]
    fn process_sorting_supports_both_pid_directions() {
        let sample = vec![
            ProcessInfo {
                pid: 22,
                name: "second".to_owned(),
                memory_kib: 800,
            },
            ProcessInfo {
                pid: 11,
                name: "first".to_owned(),
                memory_kib: 100,
            },
        ];
        let ascending = sort_processes(sample.clone(), 8, ProcessSort::PidAscending);
        let descending = sort_processes(sample, 8, ProcessSort::PidDescending);
        assert_eq!(ascending[0].pid, 11);
        assert_eq!(descending[0].pid, 22);
    }

    #[test]
    fn uptime_is_human_readable() {
        assert_eq!(
            format_uptime("90061.00 12345.00"),
            Some("1d 1h 1m".to_owned())
        );
    }
}
