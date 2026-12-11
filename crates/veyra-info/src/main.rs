use std::fs;

fn read_os_release() -> Option<String> {
    let contents = fs::read_to_string("/etc/os-release").ok()?;

    contents
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .map(|value| value.trim_matches('"').to_string())
}

fn read_kernel_release() -> Option<String> {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn read_session_value(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn read_meminfo_kib(field: &str) -> Option<u64> {
    let contents = fs::read_to_string("/proc/meminfo").ok()?;

    contents.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name != field {
            return None;
        }

        value.split_whitespace().next()?.parse().ok()
    })
}

fn read_uptime_seconds() -> Option<u64> {
    let contents = fs::read_to_string("/proc/uptime").ok()?;
    let seconds = contents.split_whitespace().next()?.parse::<f64>().ok()?;

    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }

    Some(seconds as u64)
}

fn format_uptime(total_seconds: u64) -> String {
    let days = total_seconds / 86_400;
    let hours = (total_seconds % 86_400) / 3_600;
    let minutes = (total_seconds % 3_600) / 60;

    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

fn print_session_value(label: &str, variable: &str) {
    match read_session_value(variable) {
        Some(value) => println!("{label}: {value}"),
        None => println!("{label}: unavailable"),
    }
}

fn main() {
    println!("Veyra OS — development build");
    println!("--------------------------------");

    match read_os_release() {
        Some(name) => println!("Base operating system: {name}"),
        None => println!("Base operating system: unavailable"),
    }

    match read_kernel_release() {
        Some(version) => println!("Kernel release: {version}"),
        None => println!("Kernel release: unavailable"),
    }

    println!("Architecture: {}", std::env::consts::ARCH);
    println!("Operating system: {}", std::env::consts::OS);
    print_session_value("Session type", "XDG_SESSION_TYPE");
    print_session_value("Desktop session", "XDG_CURRENT_DESKTOP");

    match (
        read_meminfo_kib("MemTotal"),
        read_meminfo_kib("MemAvailable"),
    ) {
        (Some(total), Some(available)) => {
            println!("Memory total: {} MiB", total / 1024);
            println!("Memory available: {} MiB", available / 1024);
        }
        _ => println!("Memory information: unavailable"),
    }

    match read_uptime_seconds() {
        Some(seconds) => println!("System uptime: {}", format_uptime(seconds)),
        None => println!("System uptime: unavailable"),
    }

    println!();
    println!("Early diagnostic utility; values are read from the current system.");
}

#[cfg(test)]
mod tests {
    use super::format_uptime;

    #[test]
    fn formats_minutes() {
        assert_eq!(format_uptime(3_599), "59m");
    }

    #[test]
    fn formats_hours_and_minutes() {
        assert_eq!(format_uptime(3_661), "1h 1m");
    }

    #[test]
    fn formats_days_hours_and_minutes() {
        assert_eq!(format_uptime(90_061), "1d 1h 1m");
    }
}
