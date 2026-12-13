# labwc configuration

This directory contains the first Veyra session configuration for the labwc
Wayland compositor. greetd starts labwc through `scripts/veyra-session`, which
sets Veyra's XDG session identity before handing control to labwc.

## Files

- `rc.xml`: retains labwc defaults and adds Veyra shortcuts and four named
  workspaces.
- `menu.xml`: provides a small desktop menu for the terminal, file manager,
  reconfigure action and session exit.
- `autostart`: starts Mako notifications, the Veyra top panel and dock when
  their executables are installed.
- `environment`: sets a modest cursor size and leaves keyboard layout selection
  to the user or installer.

## Initial shortcuts

| Shortcut | Action |
| --- | --- |
| Super + Enter | Open Foot terminal |
| Super + E | Open PCManFM |
| Super + R | Reload labwc configuration |
| Super + Space | Open Veyra launcher |
| Super + I | Open Veyra Settings |
| Super + F1 | Open Veyra menu |
| Super + F2 | Open Veyra System Monitor |
| Super + F3 | Open Foot and run Veyra Doctor |
| Right-click desktop | Open Veyra menu |

`Super+1` through `Super+4` switch to Home, Work, Study and Extra. The
corresponding `Super+Shift+1` through `Super+Shift+4` shortcuts move the focused
window without switching workspaces. These are native labwc actions.

The panel asks the optional `ext-workspace-v1` protocol for workspace names and
current state, and sends activation requests on a short-lived Wayland
connection. If labwc or another compositor does not advertise or honor the
protocol, those live controls are unavailable; the compositor shortcuts remain
the reliable fallback. The panel's active-application label and dock's running
indicators use the optional wlroots foreign-toplevel protocol and are likewise
best-effort.

The autostart file launches Mako, the Veyra panel and dock when installed; the
file manager remains on-demand. For a system-wide default, install these files
into `/etc/xdg/labwc/` with appropriate permissions. A user's
`~/.config/labwc/` configuration takes precedence by default, so user
customizations can override system defaults.

## Validation status

GitHub Actions checks XML syntax and expected root elements. This does not
prove behavior in a live Wayland session. Startup, shortcuts, menu actions,
workspace/window protocol support, notifications, keyboard-only use and clean
session exit still require testing on Debian 13 in a VM or on hardware.
