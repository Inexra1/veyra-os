# Veyra OS architecture

## Design principles

1. Prefer proven Debian components over reimplementing core infrastructure.
2. Use Rust as the default for Veyra-specific desktop applications and utilities; permit C and C++ where justified by native integration, library reuse or measured results.
3. Keep background services few and purposeful.
4. Measure memory, startup time and responsiveness on low-end hardware.
5. Do not trade security or reliability for a smaller idle-memory number.

## Platform

- Debian minimal provides packages, libraries, firmware and security updates.
- The Linux kernel manages hardware, memory, processes and filesystems.
- systemd manages startup and system services.
- Wayland is the display protocol.
- labwc is the initial Wayland compositor.
- greetd provides the login/session handoff.
- `veyra-session` sets the Wayland/XDG desktop identity and then executes labwc; it preserves the user session bus supplied by the login stack.
- GTK4 with Relm4 is the preferred toolkit for suitable Rust graphical applications.
- Rust is the default language for Veyra-specific applications and core logic.
- C is permitted for narrow bridges to Linux, GLib and other mature C interfaces.
- C++ is permitted for self-contained native components when a suitable C++ library/ecosystem or measured performance advantage justifies its use. Keep its ABI boundary explicit and avoid unnecessary cross-language complexity.
- Other languages may be considered case-by-case under [LANGUAGE_POLICY.md](LANGUAGE_POLICY.md).

## Initial desktop utilities

- Foot: terminal emulator
- PCManFM: file manager
- Mako: notification daemon
- labwc: window compositor

These are initial upstream choices. Veyra may replace or configure them as the project matures.

## Visual design

See [DESIGN.md](DESIGN.md) for Veyra's macOS-inspired visual direction, including the top panel, bottom dock, theme, accessibility and performance constraints. These are design goals, not implemented features yet.

## Memory policy

The long-term design target is an idle desktop below 1 GiB RAM. This must be validated with a defined test procedure, including the machine, kernel, services, display resolution and measurement method. Report both used memory and available memory; Linux uses otherwise-free RAM for cache.

## Not in scope for the first milestone

- A custom Linux kernel
- A custom package manager
- A custom init system
- A complete custom file manager
- An installer that repartitions disks automatically
- Claims of production readiness
