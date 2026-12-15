# Veyra OS

A lightweight Debian-based Linux distribution with a native desktop built primarily in Rust, with selective C and C++.

> **Development status:** Early prototype. The active branch has a verified live ISO and graphical QEMU session smoke test; full BIOS/UEFI bootloader startup, interactive desktop usability, hardware support, and a write-capable installer are not yet verified.

## What is Veyra?

Veyra combines Debian's maintained Linux foundation with an original graphical Wayland desktop. Its goal is a coherent, responsive experience for everyday computers, including older hardware. Veyra-specific desktop applications use Rust by default, with C and C++ available for components where native APIs, mature libraries or measured performance benefits justify them.

**Read the complete introduction:** [Project Overview](docs/PROJECT_OVERVIEW.md)

## Initial design

- Base: Debian 13 (Trixie)
- Kernel: upstream Debian Linux kernel
- Init/service manager: systemd
- Display protocol: Wayland
- Compositor: labwc
- Custom applications: Rust, with GTK4/Relm4
- Terminal: Foot
- File manager: PCManFM
- Notifications: Mako
- Login manager: greetd
- Initial architecture: amd64 (x86_64)
- Initial filesystem target: ext4

## Performance goal

Veyra aims to keep the desktop lightweight. An idle-memory target below 1 GiB is a design goal only; it has not been measured or guaranteed.

## Repository layout

- `crates/`: Rust applications and shared libraries
- `config/`: desktop and system configuration
- `data/`: desktop entries and original visual assets
- `docs/`: project overview, architecture, design, development and testing notes
- `scripts/`: validation and build helpers
- `packaging/`: Debian application-package builder

## Current development status

The repository contains GTK4 panel and dock applications, a launcher, settings application, system monitor, read-only diagnostics utility, installer preflight, Debian packaging and a GitHub Actions live-image workflow. Rust/package CI and a live ISO graphical QEMU session smoke test have passed on the active development branch. The ISO's kernel/initramfs was tested directly; full BIOS/UEFI bootloader startup, interactive desktop usability and hardware testing remain outstanding. No write-capable installer is available.

See the [roadmap](docs/ROADMAP.md) for completed and outstanding milestones. Do not treat a checked-in prototype or configuration file as proof that a feature has been tested on a running desktop.

## Safety

Installer preflight is read-only and does not modify disks. Do not run unreviewed partitioning or formatting commands on a computer containing important data. Any future installer must be tested in disposable virtual machines before real-device use.

## License

A project license has not yet been selected. Until one is added, do not assume that this repository grants broad reuse rights.