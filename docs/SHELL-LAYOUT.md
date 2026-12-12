# Veyra panel and dock

## Visual structure

Veyra uses a slim top panel and a centered bottom dock. The visual language
uses Veyra's own geometric brand mark and original icon family. Do not copy
application logos or artwork from registered third-party applications.

The top panel is planned to contain:
- Veyra brand/menu entry on the left.
- Workspace indicator and active application context.
- Clock and compact network, audio and battery indicators on the right.

The bottom dock is planned to contain:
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

The `veyra-shell` crate now builds two separate GTK4 applications and contains a Wayland event monitor:

- `veyra-panel`: a top-anchored Wayland layer surface with a Veyra brand/menu
  button, the active workspace name from the standard ext-workspace protocol,
  Applications and Settings shortcuts, and a local clock refreshed every
  30 seconds. Workspace snapshots arrive on protocol events; the GTK timer
  only drains the local channel and does not poll the compositor.
- `veyra-dock`: a centered bottom layer surface with pinned Apps, Files,
  Terminal and Settings launchers. It uses the tested shell-core ordering
  function and original geometric glyphs rather than copied application art.
  It now listens for `ext-foreign-toplevel-list-v1` window events and marks
  supported pinned applications with a small running dot. The monitor runs
  inside the dock process, exits if the compositor lacks the protocol, and
  does not install a separate background service. The first implementation
  marks the four known dock entries. Clicking a marked entry now asks labwc
  to activate the matching window through `zwlr_foreign_toplevel_manager_v1`;
  if no matching window or protocol is available, it falls back to launching
  the application. The request is best-effort because Wayland does not
  guarantee that the compositor will grant activation.

A small C bridge calls GTK4 Layer Shell because that library exposes the
Wayland-specific surface setup through its C ABI. Rust still owns the GTK
widgets, launch behavior and desktop policy. The panel reserves a 38-pixel
exclusive zone; the dock does not reserve screen space. Both are configured
before the windows are presented.

The labwc autostart file starts Mako, the panel and dock when each executable
is installed. Missing executables are skipped, so the current session remains
usable while packaging is unfinished.

## Remaining integration work

Network, audio and battery status backends, arbitrary running-application
entries, drag-and-drop, auto-hide and visual testing are still outstanding.
The workspace monitor uses ext-workspace-v1 and displays the active workspace
when the compositor advertises that protocol; this still needs live labwc
session validation. Existing-window activation is implemented but needs live
labwc validation. The panel's
workspace label is explicitly a neutral count rather than live state. Verify
that the selected Debian labwc version advertises the optional foreign-toplevel
protocol, and test the layer surfaces in a real labwc session before treating
their placement and exclusive-zone behavior as verified.

## Performance rules

The panel and dock should not poll system status continuously. Use event-driven
updates where available and low-frequency refresh only where necessary. The
running-window monitor receives Wayland protocol events on a dedicated thread;
the GTK dock checks its local message channel at a low frequency to apply UI
updates, not to poll the compositor.
Avoid continuous animation loops, large blur effects and default magnification.


The panel's workspace label is currently a neutral count, not live active-workspace state. Four named labwc workspaces (Home, Work, Study, Extra) are configured. Use Super+1–4 to switch and Super+Shift+1–4 to move the focused window.
