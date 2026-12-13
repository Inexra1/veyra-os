# Veyra live image

The live image is the next packaging milestone. The current configuration is
an initial amd64 Debian stable live-build setup, not yet a validated release
image.

## Build

On a Debian development system, install `live-build` and the build dependencies
required by the selected Debian release. From the repository root:

```sh
sh packaging/build-deb.sh
sudo sh scripts/build-live-image.sh
```

The script creates its working tree under `target/live-build`, copies the
Veyra application package and greetd hook into the live-build tree, configures
Debian live-build to use the moving `stable` suite, explicitly selects Debian
mode and Debian package mirrors, ignores host-level live-build defaults, disables the optional generic APT Contents index and automatic firmware discovery (Ubuntu's packaged live-build 3.0~a57 requests a suite-root Contents URL that Debian does not publish). Instead, the image explicitly installs the firmware metapackage plus common Intel, Intel Wi-Fi, and Realtek firmware packages, and uses live-build's dedicated kernel stage with the Debian `linux-image` package
stub and explicit `amd64` flavour. This makes live-build install the
`linux-image-amd64` metapackage and stage the resulting kernel and initramfs in
the locations expected by the ISO bootloader. The kernel metapackage is therefore
intentionally absent from the general package list, avoiding two competing
kernel installation paths. The script then invokes `lb build`. The package is deliberately not placed in `packages.chroot`: live-build builds a temporary signed local APT repository for that directory, which triggers interactive GnuPG key generation and fails in headless CI. Instead, a normal chroot hook installs the staged `.deb` directly with APT after the base package list is installed. This matters when building on Ubuntu-based CI runners:
their system defaults must not redirect a Debian image build to Ubuntu.
The live-build configuration explicitly sets `--initramfs live-boot` and `--initsystem systemd`; this makes live-build generate its backend package list with `live-config-systemd` instead of inheriting its default init-system choice. The package list also selects `systemd-sysv`. A chroot APT preference rejects the SysV backend and SysV init packages as a second guard. The CI dependency preflight applies the same preference before resolving the complete runtime package set, so this backend choice is checked before the expensive ISO build. The image is configured for the Debian live user `user` and enables greetd to
start the Veyra Wayland session automatically. If that session exits, greetd
falls back to the text greeter. The Debian installer is deliberately disabled using the `false` value, which is accepted by the Ubuntu 24.04 live-build version used in CI (3.0~a57) as well as newer Debian live-build releases; `none` is not accepted by that CI version. This is still a prototype, so the first image cannot be mistaken for a tested installer.
The ISO output remains inside that build directory.

A GitHub Actions workflow named **Build Veyra live ISO** is available under
Actions. It can be started manually with **Run workflow** and also runs
automatically when the desktop, live-image configuration, packaging scripts or
workflow itself change on the main branch. It uploads the ISO plus SHA-256
checksum as a short-lived artifact. Image builds are large and can take a while.
The first successful artifact still needs to be boot-tested in a virtual machine.

The workflow also writes `BUILD-INFO.txt` beside the ISO. It records the Veyra
version, target architecture, ISO filename and byte size, SHA-256 digest, source
commit and UTC build completion time. The manifest writer is exercised in CI
with a small fixture image; this tests metadata generation, not the live ISO
itself. The workflow returns ownership of the root-built image directory to the
runner before generating checksums and uploading artifacts.

See [LIVE-IMAGE-VALIDATION.md](LIVE-IMAGE-VALIDATION.md) for the VM boot and
artifact verification checklist. It is a plan; tests remain pending until
recorded against an actual artifact.

## Current limits

- amd64 only; other architectures are not configured.
- The Debian suite is `stable`, so rebuilds can change as Debian stable moves.
- Builds explicitly use Debian mirrors and ignore host live-build defaults.
- Package availability and all dependency names still require validation on
  the actual target release.
- The live session's greetd configuration, default live user, persistence,
  installer flow, graphics drivers and shutdown behavior are not yet
  configured or validated.
- The script does not write to disks, install to a computer, or change the
  host system's boot configuration.
- An ISO build succeeding does not prove that it boots or works on hardware.
