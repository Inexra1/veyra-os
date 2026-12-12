use std::env;
use std::path::PathBuf;
use std::process::Command;

fn output(command: &mut Command, description: &str) -> String {
    let result = command
        .output()
        .unwrap_or_else(|error| panic!("failed to run {description}: {error}"));
    if !result.status.success() {
        panic!(
            "{description} failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    String::from_utf8(result.stdout).expect("tool output should be UTF-8")
}

fn main() {
    println!("cargo:rerun-if-changed=c/app_catalog.c");
    println!("cargo:rerun-if-changed=c/app_catalog.h");

    let cflags = output(
        Command::new("pkg-config").args(["--cflags", "gio-2.0"]),
        "pkg-config --cflags gio-2.0",
    );
    let libs = output(
        Command::new("pkg-config").args(["--libs", "gio-2.0"]),
        "pkg-config --libs gio-2.0",
    );

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    let object = out_dir.join("app_catalog.o");
    let archive = out_dir.join("libveyra_app_catalog.a");

    let mut compiler = Command::new("cc");
    compiler.args([
        "-std=c11",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-Wpedantic",
        "-fPIC",
        "-c",
        "c/app_catalog.c",
        "-o",
    ]);
    compiler.arg(&object);
    compiler.args(cflags.split_whitespace());
    let status = compiler.status().expect("failed to run C compiler");
    assert!(
        status.success(),
        "compiling the C application catalog failed"
    );

    let status = Command::new("ar")
        .arg("crus")
        .arg(&archive)
        .arg(&object)
        .status()
        .expect("failed to run ar");
    assert!(status.success(), "creating the C bridge archive failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=veyra_app_catalog");

    for flag in libs.split_whitespace() {
        if let Some(path) = flag.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={path}");
        } else if let Some(library) = flag.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={library}");
        } else if flag == "-pthread" {
            println!("cargo:rustc-link-arg=-pthread");
        }
    }
}
