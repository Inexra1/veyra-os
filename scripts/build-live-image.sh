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
    --keyring-packages "debian-archive-keyring" \
    --architectures amd64 \
    --linux-packages none \
    --initramfs live-boot \
    --initsystem systemd \
    --binary-images iso-hybrid \
    --debian-installer false \
    --archive-areas "main contrib non-free-firmware" \
    --bootappend-live "boot=live components username=user hostname=veyra quiet"


echo "Live-build tree prepared at: $BUILD_DIR"
echo "Starting live-build. This downloads Debian packages and can take a while."
lb build
echo "Live image build finished. Inspect the generated ISO before testing it."
