#!/bin/sh
# Build a Veyra Debian 13 (Trixie) live ISO in target/live-build.
# This script only writes inside the repository's target directory.
set -eu
umask 022

if [ "$(id -u)" -ne 0 ]; then
    echo "live-build needs root privileges. Build the .deb first, then run this script with sudo." >&2
    exit 1
fi

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
BUILD_DIR="$ROOT/target/live-build"
set -- "$ROOT"/target/veyra-desktop_*.deb
DEB=$1

command -v lb >/dev/null 2>&1 || {
    echo "Debian live-build is required. Install it from Debian 13 (Trixie)." >&2
    exit 127
}
command -v dpkg-deb >/dev/null 2>&1 || {
    echo "dpkg-deb is required." >&2
    exit 127
}
if [ "$#" -ne 1 ] || [ ! -f "$DEB" ]; then
    echo "Expected exactly one Veyra package. Build it with sh packaging/build-deb.sh." >&2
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
mkdir -p \
    "$BUILD_DIR/config/archives" \
    "$BUILD_DIR/config/package-lists" \
    "$BUILD_DIR/config/includes.chroot/tmp/local-debs" \
    "$BUILD_DIR/config/includes.chroot/usr/local/sbin" \
    "$BUILD_DIR/config/includes.chroot/etc/systemd/system" \
    "$BUILD_DIR/config/hooks/normal"
cp "$ROOT/config/package-lists/veyra.list.chroot" "$BUILD_DIR/config/package-lists/"
cp "$ROOT/config/archives/veyra-init.pref.chroot" "$BUILD_DIR/config/archives/"
cp "$DEB" "$BUILD_DIR/config/includes.chroot/tmp/local-debs/"
install -m 0755 "$ROOT"/config/hooks/normal/*.hook.chroot "$BUILD_DIR/config/hooks/normal/"
install -m 0755 \
    "$ROOT/scripts/veyra-qemu-graphical-test" \
    "$BUILD_DIR/config/includes.chroot/usr/local/sbin/veyra-qemu-graphical-test"
install -m 0644 \
    "$ROOT/config/systemd/veyra-qemu-graphical-test.service" \
    "$BUILD_DIR/config/includes.chroot/etc/systemd/system/veyra-qemu-graphical-test.service"

cd "$BUILD_DIR"
echo "Using live-build: $(lb --version 2>&1 | head -n 1)"
lb config \
    --ignore-system-defaults \
    --mode debian \
    --distribution trixie \
    --mirror-bootstrap https://deb.debian.org/debian/ \
    --mirror-chroot https://deb.debian.org/debian/ \
    --mirror-binary https://deb.debian.org/debian/ \
    --mirror-chroot-security https://security.debian.org/debian-security/ \
    --mirror-binary-security https://security.debian.org/debian-security/ \
    --debootstrap-options "--include=ca-certificates" \
    --security true \
    --apt-recommends false \
    --apt-indices false \
    --firmware-chroot false \
    --keyring-packages "debian-archive-keyring" \
    --architecture amd64 \
    --linux-packages linux-image \
    --linux-flavours amd64 \
    --initramfs live-boot \
    --initsystem systemd \
    --binary-image iso-hybrid \
    --debian-installer none \
    --archive-areas "main contrib non-free-firmware" \
    --bootappend-live "boot=live components username=user hostname=veyra quiet"

echo "Live-build tree prepared at: $BUILD_DIR"
echo "Starting Debian 13 Trixie live-build. This downloads Debian packages and can take a while."
lb build
echo "Live image build finished. Inspect the generated ISO before testing it."
