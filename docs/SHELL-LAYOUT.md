# Veyra panel and dock

## Visual structure

Veyra keeps a slim full-width top panel and centered bottom dock. Its design
uses Veyra's own geometric mark, conservative opaque surfaces and shared
per-user theme/accent tokens. Do not copy Apple logos, third-party application
icons, wallpapers, sounds, fonts, or interface artwork.

The top panel is composed as:

- A keyboard-accessible Veyra menu with Applications, Settings, System Monitor,
  Terminal, Files, and Lock Screen actions.
- The active application's visible name when the optional foreign-toplevel
  protocol reports one; otherwise a neutral Desktop label. This is not a global
  application-menu bar.
- A workspace selector for Home, Work, Study and Extra.
- A centered local clock with a GTK calendar popover.
- Network and audio controls, notification actions, and clickable battery and
  system-resource summaries.

The bottom dock contains stable user-pinned applications, running indicators,
and a separate Applications/Launcher entry. Favourites can reference any
installed desktop entry, use GIO to launch it, and update the running session
when the pin file changes. The default style is compact, static and
non-magnifying; an explicit compact/comfortable size preference is supported.

## Implemented foundation

The `veyra-shell-core` crate contains dependency-free panel/dock state and
validated dock-pin parsing. `veyra-shell` builds the GTK4 panel and dock and
uses GTK Layer Shell through a small C ABI bridge. `veyra-appearance` shares
and watches per-user theme, accent, clock, resource-visibility, dock-density
and Reduce Motion preferences across Veyra GTK applications.

- `veyra-panel` uses Wayland workspace events for availability/current state
  and sends workspace activation requests from a short-lived background
  connection. A second event monitor uses the existing wlroots
  foreign-toplevel protocol to identify the active application. Both are
  best-effort; labwc may not advertise or honor optional requests.
- The clock's local date/time and GTK calendar are keyboard reachable. Users
  can select locale, 24-hour or 12-hour clock formatting.
- Network state is read from sysfs; audio state from `wpctl`; battery state
  from power-supply sysfs; memory/load from `/proc`. Status commands/files are
  sampled on a low-frequency background thread so the GTK event loop is not
  blocked. Missing network/audio controls are disabled with a clear tooltip.
- Network opens `nm-connection-editor`; audio opens `pavucontrol`; battery and
  memory summaries open Veyra System Monitor. The notification popover uses
  Mako's documented `makoctl dismiss --all` and `makoctl restore` commands.
- Dock entries use GIO desktop-file IDs for discovery and launch, display
  original glyph placeholders and expose their labels through GTK tooltips.
  Existing-window activation is best effort; when unavailable, the dock falls
  back to launching the application through GIO.
- Settings changes are atomically saved under the user's Veyra config
  directory. GTK processes watch that directory and update appearance; the
  panel responds to clock/resource settings, the dock responds to density and
  pin changes.

The optional WordCraft, GridCraft, DeckCraft, BlueJ and Brave desktop entries
are discovered and can be pinned after installation. They remain outside the
base live ISO to avoid imposing a large optional-app download and runtime
footprint on every user.

## Theme and compositor boundaries

The shared GTK theme supports light/dark preference, follows the startup GTK
theme choice for System mode, and uses Veyra blue, teal, violet or amber
accents. The panel and dock use a consistent palette and opaque surfaces. Reduce Motion disables the optional short hover transition;
no continuous animation, blur, transparency or default dock magnification is
used.

labwc remains the compositor. The current settings UI does not claim to manage
server-side decoration radius/shadows, wallpapers or global application menus:
those controls must be mapped to a tested Debian Trixie labwc capability and
verified in a running session before they are offered.

## Resource and accessibility policy

- Do not add always-running animation loops or frequent filesystem/process
  polling. System sampling is low-frequency and off the GTK event thread;
  Wayland workspace/window updates are event-driven.
- Panel menu, calendar, workspace selector, status actions and dock buttons
  use GTK keyboard focus and tooltips. Full keyboard-only and screen-reader
  review remains an acceptance test.
- QEMU CI records guest RAM/CPU after a two-minute settle period and host QEMU
  RSS/CPU separately. These automated numbers are not physical-laptop
  measurements.

## Remaining acceptance gates

The code has not been compiled or visually reviewed in this checkout. Rust
formatting, Clippy, unit tests and Debian package construction must pass before
claiming a build. The live-session CI must then verify panel/dock startup and
capture a nonblank frame. Separate review must test both low and common
resolutions, contrast, scaling, keyboard-only navigation, actual network/audio
settings launches, Mako actions, pinned-app activation and session logout. Full
BIOS/UEFI boot and physical hardware remain separate acceptance gates; no
successful graphical QEMU boot is claimed until CI actually records one.
