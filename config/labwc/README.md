# labwc configuration

This directory contains the first Veyra session configuration for the labwc Wayland compositor. greetd starts labwc through `scripts/veyra-session`, which sets Veyra's XDG session identity before handing control to labwc.

## Files

- `rc.xml`: keeps labwc's built-in keybindings and adds Veyra shortcuts.
- `menu.xml`: provides a small desktop menu for the terminal, file manager, reconfigure action and session exit.
- `autostart`: starts Mako notifications, the Veyra top panel and dock when their executables are installed.
- `environment`: sets a modest cursor size and leaves keyboard layout selection to the user or installer.

## Initial shortcuts

| Shortcut | Action |
| --- | --- |
| Super + Enter | Open Foot terminal |
| Super + E | Open PCManFM |
| Super + R | Reload labwc configuration |\n| Super + Space | Open Veyra launcher |\n| Super + I | Open Veyra Settings |
| Super + F1 | Open Veyra menu |
| Right-click desktop | Open Veyra menu |

The default labwc keybindings are retained. The autostart file launches Mako, the Veyra panel and the Veyra dock when installed; the file manager remains on-demand.

## Installation target

For a system-wide default, install these files into `/etc/xdg/labwc/` with appropriate permissions. A user's `~/.config/labwc/` configuration takes precedence by default, so user customizations can override the system defaults.

## Validation status

GitHub Actions checks XML syntax and expected root elements. This does not prove the configuration works in a live Wayland session. Startup, shortcuts, menu actions, notifications and clean session exit still require testing on a Debian machine or virtual machine.


## Workspaces

Veyra configures four named labwc workspaces: Home, Work, Study and Extra.

- `Super+1` through `Super+4`: switch to the corresponding workspace.
- `Super+Shift+1` through `Super+Shift+4`: move the focused window to that workspace without switching.

These are compositor-native labwc actions, not a custom IPC mechanism. The panel's current workspace text is still a placeholder; live workspace-state display and clickable workspace controls require a Wayland protocol integration and remain future work.

## Veyra utility shortcuts

- `Super+F2`: open the Veyra system monitor.
- `Super+F3`: open Foot and run the read-only `veyra-doctor` diagnostics.

The diagnostics shortcut opens a terminal so the PASS/WARN/FAIL report remains visible. Neither shortcut changes system settings.
