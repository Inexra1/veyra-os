# Veyra OS roadmap

This roadmap describes intended work, not completed features. Items are complete only after code, documentation and relevant tests are committed.

## Verified baseline (active development branch)

- Verified product/source revision: `a463a7d` on `arena/01dac408-veyra-os`; subsequent recorded baseline changes update verification records. The current working tree contains newer Monitor implementation and QEMU harness edits that have not been validated; this baseline evidence does not cover them.
- Rust/package tests, Clippy, formatting and optional-application integration passed: [run 49164813905](https://github.com/Inexra1/veyra-os/actions/runs/49164813905).
- Live ISO build, structural verification and graphical direct-kernel QEMU test passed: [run 49164813915](https://github.com/Inexra1/veyra-os/actions/runs/49164813915).
- ISO: `live-image-amd64.hybrid.iso`, 676,331,520 bytes; SHA-256 `5c6c31efedfe9ecc6db0fe1c3563fc9b95b0d24e41f3bc0dad97df9c0392112e`.
- QEMU verified the live user, greetd, labwc, Wayland/DRM session identity, Veyra panel and dock, Mako, nonblank 1280×800 framebuffer (83 sampled colors), two-minute idle stability and no desktop-related segfaults. The kernel/initramfs was booted directly, so firmware-driven BIOS/UEFI bootloader startup is not verified.
- Guest baseline after idle: 4,015,376 kB total and 3,575,032 kB available (440,344 kB used, about 430 MiB); CPU busy 3.0% over 5 seconds. Host QEMU peak RSS was 2,385,680 kB and peak CPU 394.4% of one logical CPU. Startup readiness was 130 seconds. These are CI/QEMU values, not physical hardware measurements. The TCG profile cannot enforce a requested CPU frequency or emulate physical DDR3L timings.

## Current Monitor candidate validation (uncommitted changes at `40b6358`)

- **Passed:** Python compilation of the new Monitor QEMU harness; shell syntax checks; `git diff --check`; package/live-build/labwc/greetd/shell/session/image-manifest checks; Python extractor tests (4 passed). These checks do not compile or execute Monitor.
- **Blocked:** `cargo fmt --all -- --check` could not start because `cargo` is absent. `rustc`, `rustfmt`, `rustup`, `qemu-system-x86_64`, `qemu-img`, `xorriso` and `tesseract` are absent as well. Clippy, Rust tests/build, Debian package and optional-app integration, ISO build/verification and graphical QEMU acceptance were not run. Local VM/container runtimes are absent; authenticated `gh codespace create` was rejected with `you cannot create codespaces with that repository`, and no Codespace is available.
- **No evidence produced:** No interactive screenshots/OCR, Monitor lifecycle or desktop verification, or guest/Monitor resource and latency measurements. The baseline CI results above do not validate this working tree.
- **Next:** Run the exact dirty working tree in a disposable Ubuntu 24.04 VM with stable Rust, GTK build dependencies, QEMU, xorriso and Tesseract as specified by the repository workflows; preserve the files and keep them uncommitted until all required checks pass.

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
- [x] Verify package availability and dependencies on Debian 13 Trixie in CI
- [x] Add an initial labwc configuration (keyboard shortcuts, menu and session environment)
- [x] Draft password-based and optional automatic greetd login configurations
- [x] Add a Veyra session startup wrapper and CI smoke test
- [x] Verify live greetd session startup and graphical shell startup in direct-kernel QEMU (shutdown paths still require broader acceptance)
- [x] Test panel/dock, Mako and base live-session integration in QEMU; full interactive workflows for Foot/PCManFM remain pending
- [ ] Verify panel exclusive-zone behavior with maximized windows and multiple monitors
- [x] Record CI/QEMU idle RAM, CPU, host QEMU usage and session startup measurements (physical hardware measurements remain pending)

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
- [ ] Complete Monitor background-sampling/UI changes, four-way process sorting, and interactive live-QEMU acceptance. Earlier baseline filter/sort source tests passed in run 49164813905, but that run does not cover the current uncommitted changes; formatting, Clippy, workspace tests/build, package/ISO validation, graphical interaction, and resource measurements remain pending.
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
- [x] Produce and structurally verify a live ISO; checksum and artifact metadata are recorded (byte-for-byte reproducibility remains to be established)
- [x] Test graphical live session in QEMU by direct kernel/initramfs boot (firmware bootloader paths remain pending)
- [ ] Test on supported physical hardware
- [ ] Publish checksums and installation documentation

## Quality gates

- No feature is described as working until it has been built and tested.
- No disk installation or partitioning is automated without a separate safety review.
- Memory goals are measured, not assumed.
- Upstream Debian security updates remain the foundation.
