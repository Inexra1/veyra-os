# Debian package prototype

Veyra currently has desktop applications and configuration templates, but no installer or bootable image. This directory adds the first local `.deb` build path for the application layer.

## Build

On a Debian development system with the GTK4, GTK4 layer-shell, Wayland, GLib/GIO, Rust, Cargo and `dpkg-deb` dependencies installed:

```sh
sh packaging/build-deb.sh
```

The script builds the Rust workspace in release mode and creates `target/veyra-desktop_<version>_<architecture>.deb`.

It stages binaries, desktop entries, the Veyra session wrapper, labwc configuration templates and documentation. The pinned DeckCraft `ATTRIBUTION.md` is included under `/usr/share/doc/deckcraft/` and checked against the exact upstream revision and SHA-256 recorded in `third-party-apps.json`, so the live ISO carries it even though the optional productivity applications are not installed by default. It does not install the package, change the active login manager, edit user accounts, partition disks, or build a bootable ISO.

## Important boundaries

- The package is an application-layer prototype, not a complete OS installer.
- Runtime dependency names and package availability must be checked against Debian 13 (Trixie) before publishing.
- greetd examples are shipped as reference templates only; the package does not overwrite `/etc/greetd/config.toml`.
- labwc configuration is installed under `/etc/xdg/labwc` as system defaults. User configuration may override it.
- No post-install or pre-removal script changes login, power, or user settings.
- Package installation and removal have not yet been tested on a real Debian installation.
