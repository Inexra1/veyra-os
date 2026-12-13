//! Read-only diagnostics for a running Veyra desktop session.
use std::{
    env,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Pass,
    Warn,
    Fail,
}

struct Check {
    name: &'static str,
    state: State,
    detail: String,
}

impl Check {
    fn new(name: &'static str, state: State, detail: impl Into<String>) -> Self {
        Self {
            name,
            state,
            detail: detail.into(),
        }
    }
}

fn executable_in(path_value: &str, program: &str) -> bool {
    env::split_paths(path_value).any(|directory| directory.join(program).is_file())
}

fn wayland_socket(runtime: &str, display: &str) -> PathBuf {
    if display.starts_with('/') {
        return PathBuf::from(display);
    }
    let name = display.strip_prefix("wayland-").unwrap_or(display);
    Path::new(runtime).join(format!("wayland-{name}"))
}

fn shown(value: &str) -> &str {
    if value.is_empty() {
        "—"
    } else {
        value
    }
}

fn check_session() -> Vec<Check> {
    let mut checks = Vec::new();
    let session_type = env::var("XDG_SESSION_TYPE").unwrap_or_default();
    if session_type == "wayland" {
        checks.push(Check::new(
            "Session type",
            State::Pass,
            "Wayland session detected",
        ));
    } else {
        checks.push(Check::new(
            "Session type",
            State::Fail,
            format!("Expected Wayland, found {}", shown(&session_type)),
        ));
    }

    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if desktop.to_lowercase().contains("veyra") {
        checks.push(Check::new("Desktop identity", State::Pass, desktop));
    } else {
        checks.push(Check::new(
            "Desktop identity",
            State::Warn,
            format!("Veyra identity not set ({})", shown(&desktop)),
        ));
    }

    let runtime = env::var("XDG_RUNTIME_DIR").unwrap_or_default();
    let display = env::var("WAYLAND_DISPLAY").unwrap_or_default();
    if display.is_empty() || (!display.starts_with('/') && runtime.is_empty()) {
        checks.push(Check::new(
            "Wayland socket",
            State::Fail,
            "WAYLAND_DISPLAY or required runtime directory is missing",
        ));
    } else {
        let socket = wayland_socket(&runtime, &display);
        if socket.exists() {
            checks.push(Check::new(
                "Wayland socket",
                State::Pass,
                format!("{} is present", socket.display()),
            ));
        } else {
            checks.push(Check::new(
                "Wayland socket",
                State::Fail,
                format!("{} was not found", socket.display()),
            ));
        }
    }
    checks
}

fn check_programs(path: &str) -> Vec<Check> {
    [
        ("labwc", true),
        ("veyra-panel", true),
        ("veyra-dock", true),
        ("veyra-launcher", true),
        ("veyra-settings", true),
        ("veyra-monitor", false),
        ("mako", false),
        ("foot", false),
        ("pcmanfm", false),
        ("nmcli", false),
        ("wpctl", false),
    ]
    .into_iter()
    .map(|(name, required)| {
        if executable_in(path, name) {
            Check::new(name, State::Pass, "available in PATH")
        } else if required {
            Check::new(name, State::Fail, "required Veyra component is missing")
        } else {
            Check::new(name, State::Warn, "optional desktop command is missing")
        }
    })
    .collect()
}

fn print_checks(checks: &[Check]) -> (usize, usize, usize) {
    let (mut passed, mut warnings, mut failed) = (0, 0, 0);
    for check in checks {
        let (tag, counter) = match check.state {
            State::Pass => ("PASS", &mut passed),
            State::Warn => ("WARN", &mut warnings),
            State::Fail => ("FAIL", &mut failed),
        };
        *counter += 1;
        println!("[{tag}] {:<20} {}", check.name, check.detail);
    }
    (passed, warnings, failed)
}

fn main() {
    let path = env::var("PATH").unwrap_or_default();
    let mut checks = check_session();
    checks.extend(check_programs(&path));
    println!("Veyra desktop diagnostics");
    println!("Read-only checks; no settings or files will be changed.\n");
    let (passed, warnings, failed) = print_checks(&checks);
    println!("\nResult: {passed} passed · {warnings} warnings · {failed} failed");
    if failed > 0 {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{executable_in, wayland_socket};
    use std::path::PathBuf;

    #[test]
    fn executable_lookup_finds_a_known_program() {
        assert!(executable_in("/bin:/usr/bin", "sh"));
    }

    #[test]
    fn wayland_socket_path_handles_default_display() {
        assert_eq!(
            wayland_socket("/run/user/1000", "wayland-0"),
            PathBuf::from("/run/user/1000/wayland-0")
        );
    }

    #[test]
    fn wayland_socket_path_handles_custom_display_name() {
        assert_eq!(
            wayland_socket("/tmp/runtime", "custom"),
            PathBuf::from("/tmp/runtime/wayland-custom")
        );
    }

    #[test]
    fn absolute_wayland_socket_path_is_preserved() {
        assert_eq!(
            wayland_socket("/run/user/1000", "/tmp/wayland-1"),
            PathBuf::from("/tmp/wayland-1")
        );
    }
}
