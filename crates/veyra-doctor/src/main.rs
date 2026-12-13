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

impl State {
    fn label(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warn => "warn",
            Self::Fail => "fail",
        }
    }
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

fn counts(checks: &[Check]) -> (usize, usize, usize) {
    checks
        .iter()
        .fold((0, 0, 0), |(passed, warnings, failed), check| {
            match check.state {
                State::Pass => (passed + 1, warnings, failed),
                State::Warn => (passed, warnings + 1, failed),
                State::Fail => (passed, warnings, failed + 1),
            }
        })
}

fn print_checks(checks: &[Check]) {
    for check in checks {
        println!(
            "[{}] {:<20} {}",
            check.state.label().to_uppercase(),
            check.name,
            check.detail
        );
    }
}

fn json_escape(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if character.is_control() => {
                escaped.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => escaped.push(character),
        }
    }
    escaped
}

fn print_json(checks: &[Check]) {
    let (passed, warnings, failed) = counts(checks);
    println!("{{");
    println!("  \"checks\": [");
    for (index, check) in checks.iter().enumerate() {
        let comma = if index + 1 == checks.len() { "" } else { "," };
        println!(
            "    {{\"name\":\"{}\",\"status\":\"{}\",\"detail\":\"{}\"}}{}",
            json_escape(check.name),
            check.state.label(),
            json_escape(&check.detail),
            comma
        );
    }
    println!("  ],");
    println!(
        "  \"summary\": {{\"passed\":{},\"warnings\":{},\"failed\":{}}}",
        passed, warnings, failed
    );
    println!("}}");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("Veyra desktop diagnostics\n\nUsage: veyra-doctor [--json]\n\nOptions:\n  --json  Print machine-readable JSON\n  -h, --help  Show this help");
        return;
    }
    if args.iter().any(|arg| arg != "--json") {
        eprintln!("Unknown argument. Use --help for usage.");
        std::process::exit(2);
    }

    let path = env::var("PATH").unwrap_or_default();
    let mut checks = check_session();
    checks.extend(check_programs(&path));
    let (_, _, failed) = counts(&checks);

    if args.iter().any(|arg| arg == "--json") {
        print_json(&checks);
    } else {
        println!("Veyra desktop diagnostics");
        println!("Read-only checks; no settings or files will be changed.\n");
        print_checks(&checks);
        let (passed, warnings, failed) = counts(&checks);
        println!("\nResult: {passed} passed · {warnings} warnings · {failed} failed");
    }

    if failed > 0 {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{executable_in, json_escape, wayland_socket};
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

    #[test]
    fn json_escape_handles_quotes_slashes_and_control_characters() {
        assert_eq!(json_escape("a\\b\"c\n"), "a\\\\b\\\"c\\n");
    }
}
