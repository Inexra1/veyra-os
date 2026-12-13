# Veyra OS

Veyra is a planned lightweight, Debian-based Linux distribution with a Rust-powered desktop experience.

> **Status:** Early development scaffold. This repository is not yet a bootable operating system or installer.

## Initial design

- Base: Debian minimal
- Kernel: Linux (upstream Debian kernel initially)
- Init/service manager: systemd
- Display protocol: Wayland
- Compositor: labwc
- Custom applications: Rust, using GTK4/Relm4 selectively
- Terminal: Foot
- File manager: PCManFM
- Notifications: Mako
- Login manager: greetd
- Filesystem: ext4
- Target architecture: x86_64
- Primary hardware target: older laptops and desktops, including systems with 4 GB RAM

## Memory goal

The project aims to keep the idle desktop lightweight. An idle-memory target below 1 GB is a design goal, not a measured result or guarantee. Every milestone must be measured on real hardware.

## Repository layout

- `crates/`: Rust workspace applications and libraries
- `config/`: desktop and system configuration templates
- `docs/`: architecture, development and testing notes
- `scripts/`: helper scripts for developers
- `packaging/`: prototype Debian application-package build

## Development status

The first milestone is a small Rust workspace and documented Debian development environment. The repository now includes an initial GTK4 desktop shell, launcher, settings application, system monitor, read-only `veyra-doctor` session diagnostics, and a prototype Debian package builder. The live image also includes a Veyra-styled Mako notification configuration. An initial Debian live-image configuration and a manual GitHub Actions ISO build workflow are now included. A read-only GTK4 installer preflight can display boot mode, architecture, memory, disks and partition details; it cannot install or modify storage. The generated image still needs a successful cloud build, virtual-machine boot test, write-capable installer and hardware validation.

## Safety and installation

Do not run partitioning, formatting or installer scripts from this repository on a computer containing important data. Dual-boot installation instructions will be documented separately and must be reviewed against the machine's actual disk layout.

## License

The project license has not yet been selected. Until one is added, the source is published for inspection but should not be assumed to grant broad reuse rights.
