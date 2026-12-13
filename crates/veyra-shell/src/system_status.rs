//! Low-cost, best-effort system status readers for the Veyra panel.
use std::fs;
use std::process::Command;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SystemStatus {
    pub network: String,
    pub audio: String,
    pub battery: String,
    pub resources: String,
}

fn read_text(path: &str) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_owned())
}

fn format_network(found_interface: bool, interface_up: bool) -> String {
    if interface_up {
        "Network online".to_owned()
    } else if found_interface {
        "Network offline".to_owned()
    } else {
        "Network —".to_owned()
    }
}

fn network_label() -> String {
    let Ok(entries) = fs::read_dir("/sys/class/net") else {
        return format_network(false, false);
    };
    let mut found_interface = false;
    let mut interface_up = false;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "lo" {
            continue;
        }
        found_interface = true;
        interface_up |=
            read_text(&format!("/sys/class/net/{name}/operstate")).as_deref() == Some("up");
    }
    format_network(found_interface, interface_up)
}

fn format_battery(capacity: Option<u8>, status: &str) -> String {
    match capacity {
        Some(level) if !status.is_empty() => format!("Battery {level}% · {status}"),
        Some(level) => format!("Battery {level}%"),
        None => "Battery —".to_owned(),
    }
}

fn battery_label() -> String {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return "Battery —".to_owned();
    };
    for entry in entries.flatten() {
        let base = entry.path();
        let kind = fs::read_to_string(base.join("type")).unwrap_or_default();
        if kind.trim() != "Battery" {
            continue;
        }
        let capacity = fs::read_to_string(base.join("capacity"))
            .ok()
            .and_then(|value| value.trim().parse::<u8>().ok());
        let status = fs::read_to_string(base.join("status"))
            .unwrap_or_default()
            .trim()
            .to_owned();
        return format_battery(capacity, &status);
    }
    "Battery —".to_owned()
}

fn format_audio(value: &str) -> String {
    let volume = value
        .split_whitespace()
        .find_map(|part| part.parse::<f32>().ok())
        .map(|level| format!("{}%", (level * 100.0).round() as u8));
    if value.contains("[MUTED]") {
        "Audio muted".to_owned()
    } else {
        volume
            .map(|level| format!("Audio {level}"))
            .unwrap_or_else(|| "Audio —".to_owned())
    }
}

fn audio_label() -> String {
    let output = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output();
    let Ok(output) = output else {
        return "Audio —".to_owned();
    };
    if !output.status.success() {
        return "Audio —".to_owned();
    }
    format_audio(&String::from_utf8_lossy(&output.stdout))
}

fn format_resources(meminfo: &str, loadavg: &str) -> String {
    let value_kib = |key: &str| {
        meminfo.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            (name == key).then(|| value.split_whitespace().next()?.parse::<u64>().ok())?
        })
    };
    let total = value_kib("MemTotal");
    let available = value_kib("MemAvailable");
    let load = loadavg
        .split_whitespace()
        .next()
        .and_then(|value| value.parse::<f32>().ok());
    match (total, available, load) {
        (Some(total), Some(available), Some(load)) if total > 0 && available <= total => {
            let used_gib = (total - available) as f64 / 1_048_576.0;
            let total_gib = total as f64 / 1_048_576.0;
            format!("RAM {used_gib:.1}/{total_gib:.1} GiB · Load {load:.2}")
        }
        _ => "System —".to_owned(),
    }
}

fn resource_label() -> String {
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let loadavg = fs::read_to_string("/proc/loadavg").unwrap_or_default();
    format_resources(&meminfo, &loadavg)
}

/// Read a compact snapshot. Call infrequently (the panel uses a 5-second interval).
pub fn read_system_status() -> SystemStatus {
    SystemStatus {
        network: network_label(),
        audio: audio_label(),
        battery: battery_label(),
        resources: resource_label(),
    }
}

#[cfg(test)]
mod tests {
    use super::{format_audio, format_battery, format_network, format_resources};

    #[test]
    fn audio_muted_state_is_reported() {
        assert_eq!(format_audio("Volume: 0.45 [MUTED]"), "Audio muted");
    }

    #[test]
    fn audio_volume_is_formatted_as_percentage() {
        assert_eq!(format_audio("Volume: 0.65"), "Audio 65%");
    }

    #[test]
    fn network_state_is_compact_and_has_an_unavailable_state() {
        assert_eq!(format_network(true, true), "Network online");
        assert_eq!(format_network(true, false), "Network offline");
        assert_eq!(format_network(false, false), "Network —");
    }

    #[test]
    fn battery_level_includes_charging_state() {
        assert_eq!(
            format_battery(Some(82), "Charging"),
            "Battery 82% · Charging"
        );
    }

    #[test]
    fn resource_snapshot_formats_memory_and_load() {
        let meminfo = "MemTotal: 4194304 kB\nMemAvailable: 2097152 kB\n";
        assert_eq!(
            format_resources(meminfo, "0.42 0.30 0.20 1/100 123"),
            "RAM 2.0/4.0 GiB · Load 0.42"
        );
    }

    #[test]
    fn missing_resource_data_is_safe() {
        assert_eq!(format_resources("", ""), "System —");
    }

    #[test]
    fn missing_battery_level_is_safe() {
        assert_eq!(format_battery(None, ""), "Battery —");
    }
}
