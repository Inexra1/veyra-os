# Veyra panel and dock

## Visual structure

Veyra uses a slim top panel and a centered bottom dock. The visual language
uses Veyra's own geometric brand mark and original icon family. Do not copy
application logos or artwork from registered third-party applications.

The top panel is intended to contain:
- Veyra brand/menu entry on the left.
- Workspace indicator and switching controls.
- Clock and compact network, audio and battery indicators on the right.

The bottom dock is intended to contain:
- User-pinned applications in a stable order.
- Running applications not already pinned.
- A small running indicator where enabled.
- No magnification by default; optional magnification belongs in Appearance
  & Motion settings and must respect Reduce Motion.

## Implemented foundation

The `veyra-shell-core` crate defines panel sections, dock preferences and
pure logic for merging pinned and running applications without duplicates.
It has no GUI dependency, so the model can be tested independently.

## Initial graphical implementation

The `veyra-shell` crate builds two separate GTK4 applications and contains
Wayland event monitors:

- `veyra-panel`: a top-anchored Wayland layer surface with a Veyra brand/menu
  button, an active-workspace label, Home/Work/Study/Extra switch buttons,
  Applications, Settings and System Monitor shortcuts, and a local clock refreshed every
  30 seconds. It also shows best-effort network, audio and battery status.
  Network status is read from sysfs, battery status from power-supply sysfs,
  and audio status from `wpctl`; a missing device or command displays a
  neutral unavailable label. Network and audio controls open the respective
  desktop settings tools when installed. System status is refreshed every
  five seconds; the resource summary reads `/proc/meminfo` and `/proc/loadavg`
  at the same low frequency. Load is the kernel load average, not a CPU
  percentage. Workspace snapshots arrive on protocol events, and the GTK
  timer only drains the local channel rather than polling the compositor.
- `veyra-dock`: a centered bottom layer surface with pinned Apps, Files,
  Terminal and Settings launchers. It uses shell-core ordering logic and
  original geometric glyphs rather than copied application art. It listens
  for `ext-foreign-toplevel-list-v1` window events and marks supported pinned
  applications with a small running dot. Clicking a marked entry asks labwc
  to activate the matching window through
  `zwlr_foreign_toplevel_manager_v1`; if no matching window or protocol is
  available, it falls back to launching the application. Activation remains
  best-effort because the compositor can decline the request.


- `veyra-monitor`: a GTK4 system monitor that samples CPU every two seconds,
  reports RAM use, one-minute load average, uptime and process count, and lists
  the eight visible processes with the highest resident-memory use. The list
  refreshes with the system metrics. Suspend, restart and shutdown actions
  require explicit confirmation and rely on systemd/logind policy permissions.
  The monitor has not yet been validated on physical hardware.


Workspace discovery and switching use the standard `ext-workspace-v1`
protocol. The panel requests activation by workspace name from a short-lived
Wayland connection, and the request runs on a background thread so it does
not block GTK's UI thread. A compositor is not required to honor an activation
request. The panel still needs live-session testing with the selected labwc
build.

A small C bridge calls GTK4 Layer Shell because that library exposes the
Wayland-specific surface setup through its C ABI. Rust owns the GTK widgets,
launch behavior and desktop policy. The panel reserves a 38-pixel exclusive
zone; the dock does not reserve screen space. Both are configured before the
windows are presented.

The labwc autostart file starts Mako, the panel and dock when each executable
is installed. Missing executables are skipped, so the session remains usable
while packaging is unfinished.

## Remaining integration work

Network, audio and battery indicators are initial best-effort implementations
and still need live hardware validation. Arbitrary running-application entries,
drag-and-drop, auto-hide and visual testing are still outstanding.
Workspace discovery, activation and existing-window activation need live
labwc session validation. Verify that the selected Debian labwc build
advertises the optional protocols before relying on them.

## Performance rules

The panel and dock should not poll system status continuously. Use event-driven
updates where available and low-frequency refresh only where necessary. The
running-window and workspace monitors receive Wayland protocol events on
dedicated threads; GTK timers only drain local message channels to apply UI
updates, not to poll the compositor.

Avoid continuous animation loops, large blur effects and default magnification.
