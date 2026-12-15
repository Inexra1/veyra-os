# Veyra macOS-inspired desktop implementation plan

This document records the approved design direction. Current source mapping and
verification status are tracked separately in
[`DESKTOP-IMPLEMENTATION-MATRIX.md`](DESKTOP-IMPLEMENTATION-MATRIX.md).

## Decision

Veyra OS will retain its Debian 13 (Trixie) base and adopt a macOS-inspired desktop direction. This is a visual and interaction direction, not a plan to copy macOS or replace Debian with Ubuntu/Linux Mint.

Veyra must keep its own name, geometric identity, original icons, applications, configuration and implementation. Do not reuse Apple logos, application icons, proprietary wallpapers, sounds, fonts or copied interface assets.

## Existing foundation to preserve

The current branch already contains useful work. Treat these as the baseline, not as disposable prototypes:

- Debian 13 live-build, upstream Debian kernel, systemd and greetd.
- Wayland session with labwc as the initial compositor.
- Rust/GTK4 Veyra panel and dock applications, plus their tested model/core crates.
- Veyra Launcher with application discovery and launch integration.
- Veyra Settings with persisted Appearance & Motion preferences.
- Veyra Monitor, Veyra Doctor and read-only installer preflight.
- Foot terminal, PCManFM file manager and Mako notifications.
- Existing Wayland protocol integrations for workspace and running-window discovery/activation.
- Existing package builder, live ISO workflow, QEMU smoke test and resource-reporting work.

Do not replace labwc, GTK4, Rust crates, greetd or system services merely to make the desktop look different. Extend the current components first. Any proposed dependency or compositor replacement must be justified by a specific missing capability, package availability, memory/performance measurements and a migration plan.

## Target desktop experience

### 1. Top menu bar

Create a slim, full-width top panel with:

- Veyra menu/brand mark at the left.
- Active application name and a small set of app-specific menu actions where supported.
- Center or near-center date/time, with a compact calendar popover.
- Right-side network, audio, battery/power and notification indicators.
- Clear keyboard and accessibility support; every control must work without hover.

Do not pretend to provide app-specific global menus for applications that do not expose that capability. Initially provide Veyra session/system actions and active-app identification; richer menus are a later capability.

### 2. Bottom dock

Retain the existing centered dock and extend it with:

- Stable user-pinned applications.
- Running application indicators and reliable click-to-activate.
- A clearly separated applications/launcher entry.
- Optional magnification, disabled by default and disabled by Reduce Motion.
- Tooltips and keyboard navigation.
- A compact fallback layout for small screens and low-resolution displays.

Do not add always-running animation loops. Dock effects must remain optional.

### 3. Windows and compositor

Keep labwc initially. Establish consistent Veyra window borders, titlebar controls, focus indication, spacing, corner radius and shadows using capabilities that labwc actually supports. Validate each setting against the Debian-packaged labwc version rather than assuming upstream options exist.

Preserve standard Wayland protocols. Do not invent labwc IPC, sway/i3 IPC or a DBus compositor-control interface. Keep current foreign-toplevel and workspace integrations best-effort and test them in a real session.

Use conservative defaults: subtle borders, small corner radius, no heavy blur, no mandatory transparency and no decorative animations. If a requested visual treatment cannot be implemented cleanly with labwc, document the limitation before considering another compositor.

### 4. Launcher and application discovery

Retain Veyra Launcher and its current application-discovery implementation. Improve its presentation into a polished searchable application grid/list with categories only when metadata is available, recent/favourite apps only when the data is real, keyboard navigation, and a clear empty-search state.

Use Veyra glyphs or properly licensed neutral symbolic icons. Never substitute copied Apple or third-party app logos.

### 5. Settings and appearance

Extend the existing Veyra Settings app rather than introducing a second settings center. Add:

- Light, dark and system theme selection; AMOLED is optional and only meaningful on OLED displays.
- Veyra accent colour and wallpaper selection.
- Dock size/position and optional magnification.
- Panel and clock preferences.
- Window decoration preferences supported by labwc.
- Reduce Motion and individually configurable optional effects.
- Plain-language performance impact explanations, clearly marked as estimates until measured.

Persist settings per user using the existing settings model. Validate values and provide safe defaults if configuration is missing or malformed.

### 6. Login, session and first-run polish

Keep greetd and the current session entry initially. Create a coherent Veyra-branded login/session experience using original artwork and a readable greeter theme. Keep password login available; automatic login must remain an explicit live-image/deployment choice, not silently become the installed-system default.

Add a first-run welcome page only if it can remain lightweight and does not require an account or network connection. It should introduce keyboard shortcuts, theme choice, network/audio settings and basic navigation.

### 7. File manager, terminal and notifications

Keep PCManFM, Foot and Mako for the first desktop release. Apply a consistent GTK/system theme where supported, configure sensible defaults and verify launch/focus/notifications. Do not fork or rewrite these applications just for branding. Revisit replacements only if measured usability gaps justify them.

### 8. System tray and status integration

Preserve current best-effort network/audio/battery indicators, but make each indicator open a real settings/control surface and show a clear unavailable state when its backend is missing. Avoid frequent polling. Prefer existing system services and event-driven updates where practical.

## Implementation phases and acceptance gates

### Phase A — Audit and design contract
- Inventory existing crates, settings keys, desktop entries, labwc configuration, package lists and session startup.
- Map each target visual element to an existing component or a narrowly scoped addition.
- Produce a screen/layout specification and original Veyra icon/colour tokens.
- Record labwc protocol/configuration capabilities available in Debian Trixie.
- No component removals in this phase.

**Gate:** documented mapping from every desktop feature to its implementation, dependency and test.

### Phase B — Core shell composition
- Refine the current panel layout into menu bar, clock/calendar and system indicators.
- Refine the current dock and launcher handoff.
- Preserve workspace/window event handling and ensure GTK UI threads are not blocked.
- Add keyboard focus, tooltips and compact-screen handling.
- Keep all decorative effects disabled by default.

**Gate:** Rust tests/Clippy pass; package builds; live session shows panel and dock; launcher and pinned-app activation work.

### Phase C — Visual consistency
- Apply shared Veyra design tokens to panel, dock, launcher, Settings and notification theme.
- Add supported labwc window decorations and conservative focus/hover states.
- Provide original wallpaper and original Veyra glyphs.
- Validate light/dark contrast and font scaling.

**Gate:** screenshot review at at least two resolutions; keyboard-only navigation; no third-party brand assets.

### Phase D — Settings and system integration
- Connect existing persisted appearance settings to actual GTK theme and shell behaviour.
- Add controls only for capabilities implemented and tested.
- Connect status indicators to real backend actions.
- Verify session startup/shutdown and greetd handoff.

**Gate:** changing a setting visibly changes the desktop and survives logout/login; unavailable hardware features fail gracefully.

### Phase E — Performance and reliability
- Measure idle guest RAM/CPU after a two-minute settle period and record host-side QEMU usage separately.
- Measure startup time, process count and interaction responsiveness.
- Test reduced-motion mode and low-end graphics.
- Fix resource-reporting and graphical-target timeout issues before claiming the QEMU desktop test passes.

**Gate:** repeatable QEMU report, successful graphical session, no persistent high-CPU animation/polling, and no regressions in existing app functions.

### Phase F — Release validation
- Test full ISO boot through BIOS and UEFI bootloaders, not only direct kernel boot.
- Verify desktop visually and interactively in QEMU with screenshots/logs.
- Test on physical hardware for graphics, audio, Wi-Fi, Bluetooth, suspend, battery and display scaling.
- Keep installer work separate; no write-capable installer is implied by this desktop plan.

**Gate:** documented test results and known limitations; no release claim based only on a successful package or structural ISO build.

## Explicit non-goals

- Do not change the Debian base to Ubuntu or Linux Mint.
- Do not copy macOS source code, proprietary assets, icons, fonts or exact interface artwork.
- Do not rewrite working Rust applications or replace mature Linux utilities without evidence.
- Do not introduce a heavy compositor or background daemon solely for cosmetic effects.
- Do not claim full macOS-style global application menus unless applications and compositor integration actually support them.
- Do not mark features complete until built and tested in a running desktop.

## Current status

This document records the approved direction and implementation plan; it does not claim that every target feature is complete. The active branch has passed Rust/package CI and a direct-kernel graphical QEMU live-session smoke test (see `ROADMAP.md` and `DESKTOP-IMPLEMENTATION-MATRIX.md`). Firmware-driven BIOS/UEFI boot, feature-specific interactive acceptance, visual review and physical hardware testing remain outstanding.
