# Veyra launcher

The launcher is a separate GTK4 window opened by the panel menu or the dock's
Applications button. It shows installed applications discovered through GIO
and the current user's XDG desktop-entry directories; it does not depend on a
fixed third-party app set.

- Search filters application names and desktop-entry identifiers as you type.
- Up/Down select the previous/next result, Enter launches the selection, and
  Escape clears the search or closes the launcher. GTK's normal focus and
  activation behavior keeps the list usable with a pointer or screen reader.
- Display names prefer the desktop-file `Name`, then the application name,
  then the desktop ID. A pinned alias is resolved only to an installed GIO
  application.
- Dock pins live at `$XDG_CONFIG_HOME/veyra/dock.conf` or
  `~/.config/veyra/dock.conf`. Each non-comment line is
  `desktop-file-id|display-label`, matching the shipped
  [`config/dock/default.conf`](../config/dock/default.conf). IDs are validated;
  duplicate, malformed, and non-installed entries are ignored. The running
  dock watches this file and updates its pins without a logout.
- The supported way to pin an app is **Veyra Settings → Dock favourites**.
  The text file can also be edited manually; installed desktop-file IDs are
  the basenames of entries under `/usr/share/applications` and the user's
  XDG application directory.
- Opening an already-running app is best-effort. The shell uses the
  foreign-toplevel protocol's activation request when the compositor supports
  it. Otherwise, it asks GIO to launch the app. Reuse/reveal behavior remains
  application- and compositor-dependent.

## Optional official application packages

The minimal live ISO does not bundle large vendor applications. Users may
install a pinned release bundle containing WordCraft, GridCraft, DeckCraft,
BlueJ and Brave by following [`OPTIONAL-APPLICATIONS.md`](OPTIONAL-APPLICATIONS.md).
The preparation helper checks the reviewed release identity, package size and
SHA-256, then verifies Debian package name, version and architecture. Installation
requires explicit confirmation and uses Debian Trixie APT for runtime
dependencies and `default-jdk`.

After installation, normal GIO/XDG discovery makes the vendor desktop entries
available to the launcher and dock. BlueJ supplies a bundled JDK for its own
runtime; the optional Debian default JDK is available to ordinary development
tools. Vendor apps remain optional and do not become background services.

## Limitations and verification

Catalog discovery is based on installed desktop entries; it does not index
AppImages or arbitrary executable files. Labels, focus and arrow-key behavior
are covered by core tests, but keyboard-only and screen-reader accessibility
requires live-session review. The launcher and dock are not considered
verified until branch CI builds them and a graphical session is inspected.
