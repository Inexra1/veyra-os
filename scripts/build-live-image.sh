#!/bin/sh
# Prepare and build a Veyra Debian live ISO in target/live-build.
# This script only writes inside the repository's target directory.
set -eu
umask 022

if [ "$(id -u)" -ne 0 ]; then
    echo "live-build needs root privileges. Build the .deb first, then run this script with sudo." >&2
    exit 1
fi

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
BUILD_DIR="$ROOT/target/live-build"
DEB=$(find "$ROOT/target" -maxdepth 1 -name 'veyra-desktop_*.deb' -print -quit)

command -v lb >/dev/null 2>&1 || {
    echo "live-build is required. Install it from the selected Debian release." >&2
    exit 127
}
command -v dpkg-deb >/dev/null 2>&1 || {
    echo "dpkg-deb is required." >&2
    exit 127
}
if [ -z "$DEB" ]; then
    echo "Build the Veyra application package first with sh packaging/build-deb.sh." >&2
    exit 1
fi

PACKAGE=$(dpkg-deb -f "$DEB" Package)
ARCH=$(dpkg-deb -f "$DEB" Architecture)
case "$PACKAGE:$ARCH" in
    veyra-desktop:amd64) ;;
    *)
        echo "Expected veyra-desktop for amd64, got $PACKAGE for $ARCH." >&2
        exit 1
        ;;
esac

rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR/config/archives" "$BUILD_DIR/config/package-lists" "$BUILD_DIR/config/includes.chroot/tmp/local-debs" "$BUILD_DIR/config/hooks/normal"
cp "$ROOT/config/package-lists/veyra.list.chroot" "$BUILD_DIR/config/package-lists/"
cp "$ROOT/config/archives/veyra-init.pref.chroot" "$BUILD_DIR/config/archives/"
cp "$DEB" "$BUILD_DIR/config/includes.chroot/tmp/local-debs/"
cp "$ROOT/config/hooks/normal/0900-veyra-greetd.hook.chroot" "$BUILD_DIR/config/hooks/normal/"
cp "$ROOT/config/hooks/normal/0910-veyra-security-source.hook.chroot" "$BUILD_DIR/config/hooks/normal/"
cp "$ROOT/config/hooks/normal/1000-install-local-debs.hook.chroot" "$BUILD_DIR/config/hooks/normal/"
chmod 0755 "$BUILD_DIR/config/hooks/normal/0900-veyra-greetd.hook.chroot" "$BUILD_DIR/config/hooks/normal/0910-veyra-security-source.hook.chroot" "$BUILD_DIR/config/hooks/normal/1000-install-local-debs.hook.chroot"

cd "$BUILD_DIR"
echo "Using live-build: $(lb --version 2>&1 | head -n 1)"
lb config \
    --ignore-system-defaults \
    --mode debian \
    --distribution stable \
    --mirror-bootstrap https://deb.debian.org/debian/ \
    --mirror-chroot https://deb.debian.org/debian/ \
    --mirror-binary https://deb.debian.org/debian/ \
    --security false \
    --apt-recommends false \
    --apt-indices false \
    --firmware-chroot false \
    --keyring-packages "debian-archive-keyring" \
    --architectures amd64 \
    --linux-packages linux-image \
    --linux-flavours amd64 \
    --initramfs live-boot \
    --initsystem systemd \
    --binary-images iso-hybrid \
    --debian-installer false \
    --archive-areas "main contrib non-free-firmware" \
    --bootappend-live "boot=live components username=user hostname=veyra quiet"


# Use a local, self-contained ISOLINUX theme. Ubuntu's live-build 3.0~a57
# dereferences the packaged theme's absolute symlinks inside the chroot; those
# links can point at bootloader packages that are only installed on the runner.
# Materialize the boot files as regular files from the runner's Debian packages
# so the chroot copy does not depend on those absolute paths.
BOOTLOADER_TEMPLATE=/usr/share/live/build/bootloaders/isolinux
ISOLINUX_SOURCE=/usr/lib/ISOLINUX/isolinux.bin
SYSLINUX_BIOS_DIR=/usr/lib/syslinux/modules/bios
if [ ! -d "$BOOTLOADER_TEMPLATE" ] || [ ! -s "$ISOLINUX_SOURCE" ] || [ ! -d "$SYSLINUX_BIOS_DIR" ]; then
    echo "Required host ISOLINUX/Syslinux bootloader files are missing." >&2
    echo "Install live-build, isolinux and syslinux-common before building." >&2
    exit 1
fi

mkdir -p config/bootloaders/isolinux
cp -a "$BOOTLOADER_TEMPLATE/." config/bootloaders/isolinux/
install -m 0644 "$ISOLINUX_SOURCE" config/bootloaders/isolinux/isolinux.bin
for module in hdt.c32 ldlinux.c32 libcom32.c32 libgpl.c32 libmenu.c32 libutil.c32 vesamenu.c32; do
    if [ ! -s "$SYSLINUX_BIOS_DIR/$module" ]; then
        echo "Required Syslinux BIOS module is missing: $SYSLINUX_BIOS_DIR/$module" >&2
        exit 1
    fi
    install -m 0644 "$SYSLINUX_BIOS_DIR/$module" "config/bootloaders/isolinux/$module"
done

# No absolute symlinks should remain for live-build to dereference in chroot.
if find config/bootloaders/isolinux -type l -print -quit | grep -q .; then
    echo "ISOLINUX theme still contains symlinks; refusing an unreliable build." >&2
    exit 1
fi
for asset in isolinux.bin ldlinux.c32 vesamenu.c32 libcom32.c32 libgpl.c32 libmenu.c32 libutil.c32; do
    test -s "config/bootloaders/isolinux/$asset" || {
        echo "ISOLINUX theme is missing required asset: $asset" >&2
        exit 1
    }
done

echo "Prepared self-contained ISOLINUX theme from installed Debian bootloader packages."
echo "Live-build tree prepared at: $BUILD_DIR"
echo "Starting live-build. This downloads Debian packages and can take a while."
lb build
echo "Live image build finished. Inspect the generated ISO before testing it."
