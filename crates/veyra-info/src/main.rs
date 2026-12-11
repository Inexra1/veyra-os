use std::fs;

fn read_os_release() -> Option<String> {
    let contents = fs::read_to_string("/etc/os-release").ok()?;

    contents
        .lines()
        .find(|line| line.starts_with("PRETTY_NAME="))
        .map(|line| line.trim_start_matches("PRETTY_NAME=").trim_matches('"').to_string())
}

fn main() {
    println!("Veyra OS — development build");
    println!("--------------------------------");

    match read_os_release() {
        Some(name) => println!("Base operating system: {name}"),
        None => println!("Base operating system: unavailable"),
    }

    println!("Architecture: {}", std::env::consts::ARCH);
    println!("Operating system: {}", std::env::consts::OS);
    println!();
    println!("This is an early diagnostic utility, not a complete system monitor.");
}
