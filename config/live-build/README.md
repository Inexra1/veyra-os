# Veyra live image

Build on amd64 Debian 13 (trixie) with Debian's `live-build`, not Ubuntu's
legacy fork. Install the desktop build dependencies described in the project
[development notes](../../docs/DEVELOPMENT.md) first. Use a disposable machine
with working chroot mounts and access to Debian mirrors.

```sh
sudo apt-get install live-build debootstrap debian-archive-keyring ca-certificates \
    gnupg squashfs-tools xorriso isolinux syslinux-common grub-pc-bin \
    grub-efi-amd64-bin mtools dosfstools
sh scripts/check-live-build-config.sh
sh packaging/build-deb.sh
sudo sh scripts/build-live-image.sh
sh scripts/verify-live-image.sh target/live-build/*.iso
```

Keep exactly one `veyra-desktop_*.deb` in `target/`. The image builder replaces
`target/live-build/` on each run. After an interrupted build, make sure there
are no remaining chroot mounts before cleaning or rebuilding.

## Build policy

- The target is Debian stable **by codename**, not a moving alias. Refresh the
  container and image suite together on release upgrades. Package revisions
  still change as updates land. Debian live-build manages `trixie-security`,
  the bootloader templates and the `linux-image-amd64` kernel stage.
- APT uses `main contrib non-free-firmware`. Firmware is explicitly selected
  rather than auto-discovered. Recommends and retained APT indices are off.
  The init preference excludes SysV; live-config uses systemd.
- After the chroot packages and includes are in place, hook 0800 installs the
  staged desktop package with APT without generating a local signing key.
  Hook 0900 then uses its template to enable greetd autologin as `user`, with
  the text greeter as fallback. The Debian installer is disabled.

## CI and verification

**Build Veyra live ISO** runs on selected main-branch changes or manual
dispatch. The Ubuntu runner builds the desktop package. A privileged Debian
container simulates APT resolution with the same components and init pins,
then runs the real build. Only run this workflow on trusted code: live-build
needs mount privileges and runs repository hooks as root.

The verifier reads the ISO with xorriso, checks BIOS and UEFI boot entries,
kernel and initramfs, then extracts the Veyra programs and greetd config
from the embedded SquashFS. Allow temporary space for the live payload.
Download and unpack the `veyra-live-amd64` artifact within seven days. Run
`sha256sum -c SHA256SUMS` from its directory and compare `BUILD-INFO.txt`
with the expected source commit. The metadata unit test uses only a fixture.

Structural checks cannot prove a successful boot, desktop operation or
hardware compatibility. Follow the [VM checklist](LIVE-IMAGE-VALIDATION.md)
before considering any release.
