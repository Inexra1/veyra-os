# Debian desktop package selection

Veyra keeps its package choices in reviewable text manifests:

- `config/packages/desktop-base.txt`: smallest initial Wayland desktop set.
- `config/packages/desktop-recommended.txt`: recommended additions for a usable daily desktop.

These files are package manifests, not installer scripts. Do not pipe them into a privileged package-management command without first checking the Debian release, package availability, hardware and the final reviewed package list.

## Base desktop

- `labwc`: Wayland compositor
- `greetd`: login/session handoff
- `foot`: terminal emulator
- `pcmanfm`: file manager
- `mako`: notification daemon
- `dbus-user-session`: per-user D-Bus session integration.
- `libgtk4-layer-shell0`: Wayland layer-shell runtime used by Veyra's top panel and dock.

The panel and dock are built against GTK4 and GTK4 Layer Shell. Their build environment needs the corresponding GTK4 and GTK4 Layer Shell development headers; the installed desktop only needs the runtime library listed above.

## Recommended daily-use additions

The recommended manifest currently selects:

- `network-manager`: Ethernet and Wi-Fi connection management.
- `pipewire`, `pipewire-pulse`, and `wireplumber`: desktop audio and media session management. Debian's PipeWire package supplies a systemd user service for on-demand startup.
- `pavucontrol`: graphical audio-device and volume controls.
- `polkitd` and `mate-polkit`: system authorization service and graphical authentication prompts for permitted desktop actions.
- `upower`: battery and power-device information.
- `brightnessctl`: laptop screen-backlight control where supported by the hardware.
- `swayidle` and `swaylock`: Wayland idle handling and screen locking.
- `fonts-dejavu-core` and `fonts-noto-core`: basic readable font coverage.
- `xdg-user-dirs`: standard user folders such as Documents and Downloads.

The recommended list is a starting point. We must verify that the selected packages install together cleanly and that the relevant services and session components work on real hardware before calling the desktop usable.

## Optional hardware and compatibility features

Keep hardware-dependent or legacy-application components out of the smallest base image. Candidate optional packages include Bluetooth support and XWayland for older X11 applications. The final choices must be tested with the actual laptop and the Windows-application compatibility plan.

## Still requiring validation

- Firmware availability for the laptop's exact Wi-Fi, graphics, audio and Bluetooth hardware.
- Whether NetworkManager's chosen desktop integration is sufficient before the Veyra settings app exists.
- Suspend, resume, lid-close and battery behavior.
- Screen-lock activation and idle timeouts.
- Audio input/output switching and microphone support.
- Font rendering and locale coverage.
- Accessibility tools and assistive-technology support.

## Package policy

A small package count is not more important than basic security, usability and hardware support. Prefer Debian 13 (Trixie) packages and Trixie security updates. Do not bundle proprietary browsers, Java runtimes, Wine or Bottles into the minimal base image; make those user-selectable additions with clear licensing and compatibility notes.
