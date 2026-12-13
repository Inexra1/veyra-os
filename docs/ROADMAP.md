# Veyra OS roadmap

This roadmap describes intended work, not completed features. Items are complete only after code, documentation and relevant tests are committed.

## Milestone 0 — Repository foundation

- [x] Establish the Rust workspace
- [x] Add the first diagnostic command
- [x] Document the initial architecture
- [x] Add a beginner development guide
- [x] Confirm CI passes on GitHub Actions

## Milestone 1 — Core development quality

- [x] Add formatting, lint, test and build workflow
- [x] Add basic tests for diagnostic output formatting
- [x] Add automated checks for shell scripts
- [ ] Define a release/versioning policy

## Milestone 2 — Wayland session prototype

- [x] Draft base and recommended Debian package manifests
- [ ] Verify package availability and dependencies on the selected Debian release
- [x] Add an initial labwc configuration (keyboard shortcuts, menu and session environment)
- [x] Draft password-based and optional automatic greetd login configurations
- [x] Add a Veyra session startup wrapper and CI smoke test
- [ ] Verify greetd session startup and shutdown
- [ ] Test panel/dock layer placement, Mako, Foot and PCManFM integration
- [ ] Verify panel exclusive-zone behavior with maximized windows and multiple monitors
- [ ] Record idle RAM and boot measurements

## Milestone 3 — Veyra desktop applications

- [x] Implement initial GTK4 Wayland layer-shell top panel and bottom dock windows
- [x] Add panel sections, dock state/ordering model and per-user dock pin configuration
- [x] Build an initial GTK4 graphical application launcher window
- [x] Add manual application-catalog refresh and a clear no-results search state
- [x] Add Rust launcher core with GLib/GIO C discovery and launch bridge
- [x] Build an initial GTK4 Appearance & Motion settings application
- [x] Create a Rust settings model with motion presets, Reduce Motion override and TOML serialization
- [ ] Connect saved settings to real compositor and desktop behaviour
- [x] Save appearance and motion preferences per user
- [x] Add the first event-driven running-window monitor and pinned-app indicators (Wayland protocol integration; live-session validation pending)
- [x] Add click-to-activate for an already-running pinned app through the wlroots foreign-toplevel protocol (live-session validation pending)
- [x] Add event-driven active-workspace monitoring through ext-workspace-v1 (live-session validation pending)
- [x] Add initial low-frequency network, audio and battery status indicators (live hardware validation pending)
- [x] Add a compact five-second RAM-use and system-load summary to the panel
- [x] Add read-only `veyra-doctor` checks for session identity, Wayland socket and required components
- [x] Add and package a compact Veyra Mako notification theme
- [x] Add a lightweight GTK4 system monitor with CPU sampling, memory and swap usage, load average, uptime, process count and a top-eight resident-memory process view
- [x] Add confirmation-gated suspend, restart and shutdown controls (requires systemd/logind policy permission)
- [ ] Evaluate GTK4/Relm4 dependency and memory costs on target hardware
- [ ] Implement and test the Subtle motion defaults and optional visual effects

## Milestone 4 — Packaging and images

- [x] Add a GTK4 installer preflight that reads boot mode, architecture, memory, disks and partition details without modifying them
- [x] Add cautious read-only partition labels for EFI, likely Windows-related, encrypted, swap, mounted and unknown partitions
- [x] Add per-disk review warnings for mounted, removable, read-only, EFI, possible Windows, encrypted and unknown layouts
- [x] Add read-only per-device storage assessment with partition counts and best-effort live-media mount detection
- [x] Display stable disk identity metadata (serial/WWN) and partition-table type for safer manual identification
- [x] Explicitly identify and exclude disks containing the running `/`, `/boot`, or `/boot/efi` mounts from future target consideration
- [x] Expand structured per-disk assessment with independent EFI, Windows-heuristic, encrypted, swap, mounted and unknown partition counts plus device flags
- [x] Document installer safety boundaries and future dual-boot requirements

- [x] Add a prototype Debian package builder for Veyra applications (CI package validation pending)
- [x] Add an initial Debian live-build package list, build script and CI structural checks
- [x] Configure the live image to start Veyra through greetd as the live user
- [x] Add a manual GitHub Actions cloud ISO build workflow with checksum and artifact upload
- [x] Attach ISO version, architecture, byte size, SHA-256 and source-commit metadata to cloud build artifacts
- [ ] Produce and verify a reproducible live ISO
- [ ] Test the image in a virtual machine
- [ ] Test on supported physical hardware
- [ ] Publish checksums and installation documentation

## Quality gates

- No feature is described as working until it has been built and tested.
- No disk installation or partitioning is automated without a separate safety review.
- Memory goals are measured, not assumed.
- Upstream Debian security updates remain the foundation.
