fn main() {
    println!("cargo:rerun-if-changed=c/layer_shell.c");

    let library = pkg_config::Config::new()
        .probe("gtk4-layer-shell-0")
        .expect("GTK4 Layer Shell development files are required");

    let mut build = cc::Build::new();
    build.file("c/layer_shell.c");
    for include in library.include_paths {
        build.include(include);
    }
    build
        .warnings(true)
        .extra_warnings(true)
        .compile("veyra_layer_shell_bridge");
}
