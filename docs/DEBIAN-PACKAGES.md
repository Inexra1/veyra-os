# Debian desktop package selection

The initial package manifest is at `config/packages/desktop-base.txt`.

It is intentionally a plain list for review. It is not an installer and must not be piped into a privileged package-management command without first checking the Debian release, package availability and the target machine.

## Initial choices

- `labwc`: Wayland compositor
- `greetd`: login/session handoff
- `foot`: terminal emulator
- `pcmanfm`: file manager
- `mako`: notification daemon
- `dbus-user-session`: per-user D-Bus session integration

## Still to decide

- Network management approach
- Audio stack and volume controls
- Bluetooth support
- Fonts and locale defaults
- Power management for laptops
- Firmware package policy
- Screen locking and idle handling
- Accessibility tools

These decisions should be made before producing a daily-use image. A minimal package count is not more important than basic security, usability and hardware support.
