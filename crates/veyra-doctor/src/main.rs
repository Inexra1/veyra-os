//! Read-only diagnostics for a running Veyra desktop session.
use std::{env, path::{Path, PathBuf}};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State { Pass, Warn, Fail }
struct Check { name: &'static str, state: State, detail: String }
impl Check {
    fn new(name: &'static str, state: State, detail: impl Into<String>) -> Self {
        Self { name, state, detail: detail.into() }
    }
}
fn executable_in(path_value: &str, program: &str) -> bool {
    env::split_paths(path_value).any(|dir| dir.join(program).is_file())
}
fn wayland_socket(runtime: &str, display: &str) -> PathBuf {
    let name = display.strip_prefix("wayland-").unwrap_or(display);
    Path::new(runtime).join(format!("wayland-{name}"))
}
fn check_session() -> Vec<Check> {
    let mut out = Vec::new();
    let kind = env::var("XDG_SESSION_TYPE").unwrap_or_default();
    out.push(if kind == "wayland" {
        Check::new("Session type", State::Pass, "Wayland session detected")
    } else {
        Check::new("Session type", State::Fail, format!("Expected Wayland, found {}", shown(&kind)))
    });
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    out.push(if desktop.to_lowercase().contains("veyra") {
        Check::new("Desktop identity", State::Pass, desktop)
    } else {
        Check::new("Desktop identity", State::Warn, format!("Veyra identity not set ({})", shown(&desktop)))
    });
    let runtime = env::var("XDG_RUNTIME_DIR").unwrap_or_default();
    let display = env::var("WAYLAND_DISPLAY").unwrap_or_default();
    if runtime.is_empty() || display.is_empty() {
        out.push(Check::new("Wayland socket", State::Fail, "XDG_RUNTIME_DIR or WAYLAND_DISPLAY is missing"));
    } else {
        let socket = wayland_socket(&runtime, &display);
        out.push(if socket.exists() {
            Check::new("Wayland socket", State::Pass, format!("{} is present", socket.display()))
        } else {
            Check::new("Wayland socket", State::Fail, format!("{} was not found", socket.display()))
        });
    }
    out
}
fn shown(value: &str) -> &str { if value.is_empty() { "—" } else { value } }
fn check_programs(path: &str) -> Vec<Check> {
    [
        ("labwc", true), ("veyra-panel", true), ("veyra-dock", true),
        ("veyra-launcher", true), ("veyra-settings", true),
        ("veyra-monitor", false), ("mako", false), ("foot", false),
        ("pcmanfm", false), ("nmcli", false), ("wpctl", false),
    ].into_iter().map(|(name, required)| {
        if executable_in(path, name) {
            Check::new(name, State::Pass, "available in PATH")
        } else if required {
            Check::new(name, State::Fail, "required Veyra component is missing")
        } else {
            Check::new(name, State::Warn, "optional desktop command is missing")
        }
    }).collect()
}
fn print_checks(checks: &[Check]) -> (usize, usize, usize) {
    let (mut pass, mut warn, mut fail) = (0, 0, 0);
    for item in checks {
        let (tag, count) = match item.state {
            State::Pass => ("PASS", &mut pass),
            State::Warn => ("WARN", &mut warn),
            State::Fail => ("FAIL", &mut fail),
        };
        *count += 1;
        println!("[{tag}] {:<20} {}", item.name, item.detail);
    }
    (pass, warn, fail)
}
fn main() {
    let path = env::var("PATH").unwrap_or_default();
    let mut checks = check_session();
    checks.extend(check_programs(&path));
    println!("Veyra desktop diagnostics");
    println!("Read-only checks; no settings or files will be changed.\n");
    let (pass, warn, fail) = print_checks(&checks);
    println!("\nResult: {pass} passed · {warn} warnings · {fail} failed");
    if fail > 0 { std::process::exit(1); }
}
#[cfg(test)]
mod tests {
    use super::{executable_in, wayland_socket};
    use std::path::PathBuf;
    #[test]
    fn executable_lookup_finds_a_real_path_entry() {
        let path = std::env::var("PATH").unwrap_or_default();
        let first = std::env::split_paths(&path).next().expect("PATH has an entry");
        let candidate = std::fs::read_dir(first).expect("PATH directory is readable")
            .next().expect("PATH directory is not empty").expect("directory entry");
        let name = candidate.file_name().into_string().expect("UTF-8 executable name");
        assert!(executable_in(&path, &name));
    }
    #[test]
    fn wayland_socket_path_handles_default_display() {
        assert_eq!(wayland_socket("/run/user/1000", "wayland-0"), PathBuf::from("/run/user/1000/wayland-0"));
    }
    #[test]
    fn wayland_socket_path_handles_custom_display_name() {
        assert_eq!(wayland_socket("/tmp/runtime", "custom"), PathBuf::from("/tmp/runtime/wayland-custom"));
    }
}
