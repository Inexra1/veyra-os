# Veyra application launcher foundation

## Responsibilities

The launcher is intended to provide a fast searchable view of installed graphical applications. This first foundation separates responsibilities:

- Rust owns application records, search, ranking and future keyboard-navigation state.
- A small C bridge uses GLib's `GAppInfo` API to enumerate visible desktop applications and request launches.
- The C bridge does not implement search, UI layout, settings or a background service.
- The launcher reads the current desktop application database; it does not maintain a second package database.

## Current implementation

The `veyra-launcher-core` crate provides:

- Discovery of applications visible through GLib's desktop application API.
- Rust-owned copies of desktop ID, display name and executable metadata.
- Case-insensitive search across name, desktop ID and executable.
- Multi-word matching and deterministic ranking.
- Launch requests by exact desktop-file ID through GLib.

The C bridge is deliberately narrow. Rust callers interact through the safe `AppCatalog` wrapper rather than calling raw C functions themselves.

## Security and reliability boundaries

- Launch requests use GLib's desktop application metadata, not a shell command assembled from search text.
- Search input is never executed.
- Desktop files and their launch metadata are supplied by installed applications and should be treated as system data.
- The bridge reports whether GLib accepted the launch request; it does not claim that the application completed startup successfully.
- The launcher runs as the logged-in standard user, never as root.

## Not implemented yet

- Graphical launcher window or panel integration.
- Keyboard navigation, categories, favorites and recent applications.
- Live refresh after application install/remove events.
- User-pinned shortcuts and persistence.
- Icon rendering and accessibility review.
- End-to-end testing in a running Wayland session.

## Build requirements

The C bridge requires a C compiler, `pkg-config` and the GLib/GIO development package. On Debian-based systems these are provided by `gcc`, `pkg-config` and `libglib2.0-dev`.

CI compiles the bridge with strict C warnings and runs its null-input checks, then builds and tests the Rust workspace.
