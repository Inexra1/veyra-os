# Veyra application launcher

The launcher is a native GTK4 graphical application backed by the Rust
application catalog and its small GLib/GIO C bridge.

## Current implementation

- Opens a searchable graphical application list.
- Discovers visible desktop applications through the desktop application
  database rather than maintaining a hard-coded list.
- Supports case-insensitive multi-word search.
- Activates a row to launch its exact desktop application ID.
- Provides a manual refresh control to rescan installed applications after software changes.
- Shows a clear empty state when a search has no matches.
- Uses a simple Veyra geometric placeholder mark instead of copying existing
  application logos, icons, or registered app artwork.

## Design and identity

Veyra's own icon family will be designed as original geometric symbols with a
consistent grid, stroke weight, corner language, and palette. The launcher
must not bundle third-party application logos or reuse recognizable artwork
from existing registered applications. App names may still be displayed as
plain text so users can identify software they installed.

## Build requirements

The launcher uses GTK4 and the existing veyra-launcher-core crate. On Debian,
the development environment needs the GTK4 development package and pkg-config
in addition to the GLib/GIO development dependencies.

## Not implemented yet

This is an initial window prototype, not a finished shell component. Favorites,
categories, original finished icon artwork, keyboard navigation polish,
automatic catalog-change notifications, accessibility review, packaging,
and testing in a real labwc Wayland session remain future work. The prototype has not yet been
measured for RAM or startup time on the target low-end laptop.
