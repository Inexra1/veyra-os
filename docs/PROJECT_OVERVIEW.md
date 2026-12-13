# Veyra OS — project overview

## Introduction

Veyra OS is an independent, lightweight Linux distribution built on Debian. Its goal is to provide a complete graphical desktop that feels calm, coherent and responsive on everyday computers, including older laptops with limited memory.

Veyra is not a new kernel or a Linux system written entirely from scratch. It combines Debian's maintained operating-system foundation with a desktop experience and utilities developed specifically for Veyra. Rust is the default language for Veyra applications and core desktop logic. C and C++ are also approved for carefully scoped native components when they provide a concrete integration, library-compatibility or measured performance benefit. GTK4 provides graphical interfaces where appropriate.

The visual direction takes inspiration from the simplicity and spatial organization of modern desktop environments, while retaining its own identity, interface, icons and implementation. Veyra does not intend to copy another operating system or reuse third-party application branding.

> **Development status:** Veyra is an early prototype. Rust/package CI and a live ISO graphical QEMU session smoke test have passed on the active development branch. Full BIOS/UEFI bootloader startup, interactive desktop usability, hardware support and a write-capable installer remain unverified.

## Project goals

- Deliver a complete graphical Wayland desktop, not a terminal-only distribution.
- Keep the default installation lightweight and responsive, especially on modest hardware.
- Use Debian packages and security maintenance instead of rebuilding foundational operating-system components.
- Use Rust by default for Veyra-specific desktop tools, while allowing C and C++ where their native integration or ecosystem offers a clear advantage.
- Provide a consistent visual language across the panel, dock, launcher and settings.
- Make system actions understandable and confirmation-gated.
- Treat storage safety, accessibility, reliability and measurable performance as requirements.
- Keep Windows application compatibility optional rather than starting Wine or Bottles automatically.

## How Veyra is built

Veyra is assembled in layers:

1. **Debian base:** Debian supplies the package ecosystem, system libraries, firmware, and the upstream Linux kernel.
2. **System services:** systemd manages system startup and services. The initial session handoff uses greetd.
3. **Wayland desktop:** Wayland is the display protocol and labwc is the initial compositor/window manager.
4. **Desktop toolkit:** GTK4 and Relm4 are used for suitable graphical applications. Rust contains most Veyra-specific application and model logic.
5. **Veyra shell:** the custom panel, dock, launcher, settings and system monitor provide the Veyra desktop experience.
6. **System utilities:** established Linux tools provide functions such as terminal access, file management, notifications, networking and audio.
7. **Packaging and image creation:** a Debian package bundles Veyra applications and configuration. Debian live-build is used to assemble a live ISO in GitHub Actions.

This approach avoids maintaining a custom kernel, package manager or init system. It lets the project focus its effort on the desktop experience while relying on Debian for foundational system maintenance.

## Technology choices

| Area | Initial choice | Responsibility |
|---|---|---|
| Base distribution | Debian 13 (Trixie) | Packages, libraries and system foundation |
| Architecture | amd64 (x86_64) | Initial supported build target |
| Kernel | Debian Linux kernel | Hardware, processes, memory and filesystems |
| Init and services | systemd | Boot and service management |
| Display protocol | Wayland | Communication between clients and compositor |
| Compositor | labwc | Window management and desktop composition |
| Login/session handoff | greetd | Starting a user desktop session |
| Default language | Rust | Veyra applications and desktop logic |
| Native integration languages | C and C++ selectively | System-library bridges and components where native APIs or libraries justify them |
| GUI toolkit | GTK4 / Relm4 | Native graphical interfaces |
| Integration language | C, selectively | Narrow bridges to mature system libraries |
| Terminal | Foot | Terminal emulator |
| File manager | PCManFM | File browsing |
| Notifications | Mako | Desktop notifications |
| Filesystem target | ext4 | Initial installation target |

Rust remains the default, not an exclusive requirement. Additional languages may be approved case-by-case when they meet the language policy in [LANGUAGE_POLICY.md](LANGUAGE_POLICY.md). These are implementation choices, not a promise that every component is already fully integrated or validated.

## Desktop components

The current Rust workspace includes the following applications and libraries:

- **Veyra Shell:** the top panel and bottom dock prototype.
- **Veyra Launcher:** an application launcher with live application discovery and launch integration.
- **Veyra Settings:** appearance and motion preferences, including a settings model and per-user persistence.
- **Veyra Monitor:** a compact system monitor for CPU, memory, load, uptime and process information.
- **Veyra Doctor:** read-only checks for the Wayland session and required desktop components.
- **Veyra Installer Preflight:** a read-only hardware and storage inventory intended to support a future installer. It does not partition, format or install an operating system.
- **Core libraries:** shared information, launcher, shell and settings models.

The desktop configuration also includes named workspaces, keyboard shortcuts, notification styling, session startup configuration and initial network/audio/battery indicators. Some Wayland protocol integrations and hardware-dependent indicators still require validation in a running session.

## Visual and interaction direction

Veyra aims for a restrained desktop layout with a slim top panel, centered bottom dock, searchable application launcher, consistent appearance and motion settings, original Veyra icons, keyboard shortcuts, multiple workspaces, reduced-motion support and clear confirmations for power actions.

The design is a work in progress. A configured feature should not be described as fully working until it has been built and tested in a live desktop session. The current ISO's kernel/initramfs was booted directly by QEMU; this confirms a graphical live session, not firmware-driven BIOS/UEFI bootloader startup or interactive acceptance.

## Performance philosophy

The project is intended to work well on older laptops and desktops. An idle-memory target below 1 GiB remains an aspiration, not a guarantee. The known-good CI/QEMU baseline reported about 423 MiB guest RAM used and 2.3% guest CPU busy after two minutes idle, with desktop readiness around 100 seconds. These are virtualized CI measurements, not physical-hardware results. Future reports should state machine profile, resolution, service set, startup state and sampling window, and distinguish guest used/available memory from host QEMU RSS/CPU.

Veyra will prefer a small number of purposeful background services, low-frequency status polling and established system components over unnecessary custom daemons.

## Windows application compatibility

Wine and Bottles are planned as optional compatibility tools. They should not start automatically at boot or login. If a Windows application is launched, its compatibility environment should remain available for the desktop session and shut down as part of normal system shutdown/restart, rather than stopping merely because one application window closes. This behaviour still needs implementation and testing.

## Build and development process

The source is maintained in the [Veyra OS GitHub repository](https://github.com/Inexra1/veyra-os).

- `crates/` contains the Rust workspace.
- `config/` contains desktop, login, notification and live-image configuration.
- `data/` contains desktop entries and original visual assets.
- `docs/` contains architecture, design, development and validation documents.
- `packaging/` builds the Veyra Debian application package.
- `scripts/` contains validation and image-build helpers.
- `.github/workflows/` runs automated checks and cloud builds.

The normal development checks include Rust formatting, Clippy, tests, workspace compilation, shell-script syntax checks, configuration validation and Debian package construction. The ISO workflow builds the Debian package, validates its declared runtime dependencies against Debian 13 Trixie, then invokes live-build and publishes the ISO with checksum and build metadata if all stages succeed.

A successful package build does not prove that the complete desktop boots. The current ISO has passed a direct-kernel graphical QEMU smoke test; full BIOS/UEFI bootloader startup, feature-specific interactive testing and physical hardware validation remain separate gates.

## Safety and installation status

The current installer-related code is preflight-only and read-only. It inventories disks and partitions and highlights layouts that need extra care. It does not write to disks.

A future installer must have explicit user confirmation, clear disk identity information, safe handling of Windows and encrypted partitions, and thorough testing on disposable virtual machines before being recommended for real computers. Back up important data before any future installation process and review dual-boot changes with an experienced adult.

## Current limitations

- A live ISO was built and structurally verified; its kernel/initramfs booted directly in QEMU to a graphical session. Firmware-driven BIOS/UEFI bootloader paths remain unverified.
- The QEMU session verified greetd, labwc, the Wayland/DRM session, Veyra panel and dock, Mako, a nonblank 1280×800 framebuffer and idle stability. Interactive usability and input workflows still need validation.
- Hardware indicators, power actions on real devices, login behavior across firmware paths and shutdown need further validation.
- No write-capable installer is available.
- CI/QEMU measurements exist, but idle performance and responsiveness still need measurements on target hardware.
- Wine/Bottles session lifecycle integration remains planned.
- The project's release/versioning policy and license still need to be selected.

## Roadmap

1. Preserve the verified direct-kernel QEMU live-session baseline and keep Rust/package CI passing.
2. Complete feature-specific interactive checks for launcher, settings persistence, workspaces, pinned-app activation, notifications and status actions.
3. Test full ISO boot through BIOS and UEFI bootloaders in disposable virtual machines.
4. Review visuals, keyboard navigation, scaling and accessibility at multiple resolutions.
5. Measure startup, memory use and responsiveness on supported physical hardware, distinct from QEMU metrics.
6. Improve the installer only after the live system is dependable; test all disk-writing behaviour in disposable virtual machines first.
7. Document limitations and complete release qualification before any public release.

See [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](ARCHITECTURE.md), [DESIGN.md](DESIGN.md) and [COMPATIBILITY.md](COMPATIBILITY.md) for the more detailed project plans.
