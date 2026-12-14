# Veyra live image

The live image is an amd64 Debian 13 (Trixie) prototype. Its build and
verification scripts describe intended checks; they are not evidence that this
branch has produced a bootable ISO or passed the graphical-session test.

## Build

Build the Debian application package on a system with the Rust and GTK4
layer-shell development dependencies installed:

```sh
sh packaging/build-deb.sh
```

Run live-build from Debian 13 Trixie with the build dependencies listed below,
or use the GitHub Actions workflow, which performs the image build in a
privileged `debian:trixie-slim` container:

```sh
sudo apt-get install live-build debootstrap debian-archive-keyring ca-certificates \
    gnupg squashfs-tools xorriso isolinux syslinux-common grub-pc-bin \
    grub-efi-amd64-bin mtools dosfstools
sh scripts/check-live-build-config.sh
sudo sh scripts/build-live-image.sh
sh scripts/verify-live-image.sh target/live-build/*.iso
```

Keep exactly one `veyra-desktop_*.deb` in `target/`. The image builder replaces
`target/live-build/` on each run. After an interrupted build, ensure no chroot
mounts remain before cleaning or rebuilding.

## Build policy

- The target is the `trixie` suite by codename, not a moving alias. Debian
  live-build uses explicit Debian main and Trixie security mirrors; review the
  package archive and security suite together on release upgrades.
- APT uses `main contrib non-free-firmware`. Firmware is explicitly selected
  rather than auto-discovered. Recommends and retained APT indices are off.
  The init preference excludes SysV; live-config uses systemd. Since
  `live-config` only recommends `user-setup`, that account-creation backend is
  listed explicitly: without recommendations it is otherwise absent and the
  `user` account required by greetd is never created.
- The package list omits `linux-image-amd64`; live-build's dedicated kernel
  stage selects it and stages the kernel/initramfs for the ISO.
- The Veyra package is staged in `includes.chroot`, not `packages.chroot`, so
  live-build does not generate a temporary signed local APT repository.
  Ordered hook `0800` installs the package with APT before hook `0900` reads its
  greetd template and enables autologin as the Debian live user `user`.
- The QEMU readiness reporter and systemd unit are included in the image but
  run only when `veyra.qemu_test=1` is present on the kernel command line.

## CI and verification

**Build Veyra live ISO** runs manually and for relevant trusted pull requests
and main-branch changes. The Ubuntu runner builds the Debian package and
provides graphical/ISO verification tools. A privileged Debian Trixie
container simulates APT resolution with the image's package list and init
preference, installs the Debian live-build toolchain, and builds the ISO. The
workflow checks out code without persisting a GitHub token because live-build
runs repository hooks as root inside that container.

`scripts/verify-live-image.sh` inspects the resulting ISO itself: BIOS and UEFI
El Torito entries, live kernel/initramfs, SquashFS, expected Veyra executables,
and the embedded greetd configuration. This is a structural check, not a boot
test. The workflow then runs `scripts/test-live-kernel-boot.sh`, which boots the
ISO's actual live kernel and initramfs in QEMU, checks the Veyra Wayland session,
and captures a nonblank virtual framebuffer and guest/host diagnostics.

The QEMU test deliberately bypasses the ISO bootloader. It does not prove BIOS
or UEFI boot, interactive usability, or physical-hardware compatibility. The
QEMU-only session wrapper selects GTK's Cairo renderer because the CI's Mesa
llvmpipe driver segfaulted in the TCG virtual GPU; normal sessions retain GTK's
default renderer selection. The test checks that labwc, panel, dock, Mako and
the Wayland socket survive a continuous two-minute idle observation and that
no related segmentation fault occurs. It then samples guest RAM and CPU, with
host QEMU RSS and CPU measured separately. Guest resources are sized from the
available host runner capacity with host headroom; the test does not apply an
artificial CPU, RAM, disk, or I/O limit. TCG does not emulate a fixed guest CPU
frequency or physical RAM timings. These are CI smoke-test measurements, not
target-laptop benchmarks.

The workflow writes `BUILD-INFO.txt` beside the ISO, including version,
architecture, filename, size, SHA-256, source commit, and build time. The
metadata writer's fixture test checks metadata generation only. A successful
package build, ISO structural inspection, or direct-kernel QEMU test is not a
substitute for full BIOS/UEFI, interactive, or hardware testing.

See [LIVE-IMAGE-VALIDATION.md](LIVE-IMAGE-VALIDATION.md) for the outstanding
manual VM and hardware acceptance checklist. The ISO is not a release until
those gates are completed and documented. The build does not install to a
computer or change the host's boot configuration; the installer remains
preflight-only and read-only.
