#!/bin/sh
# Build a local Veyra desktop .deb from the Rust workspace.
# Run from any directory with: sh packaging/build-deb.sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
ARCH=$(dpkg --print-architecture)
if [ -z "$VERSION" ] || [ -z "$ARCH" ]; then
    echo "Could not determine package version or Debian architecture." >&2
    exit 1
fi

command -v cargo >/dev/null 2>&1 || { echo "cargo is required." >&2; exit 127; }
command -v dpkg-deb >/dev/null 2>&1 || { echo "dpkg-deb is required." >&2; exit 127; }

cargo build --release --workspace --bins

STAGE="$ROOT/target/package-root"
OUTPUT="$ROOT/target/veyra-desktop_${VERSION}_${ARCH}.deb"
rm -rf "$STAGE"
mkdir -p "$STAGE/DEBIAN" "$STAGE/usr/bin" \
    "$STAGE/usr/share/applications" "$STAGE/usr/share/icons/hicolor/scalable/apps" "$STAGE/usr/share/veyra" \
    "$STAGE/usr/share/doc/veyra-desktop" "$STAGE/etc/xdg/labwc" \
    "$STAGE/etc/greetd" "$STAGE/etc/xdg/mako"

for binary in veyra-launcher veyra-panel veyra-dock veyra-settings veyra-monitor veyra-installer veyra-info veyra-doctor; do
    if [ -x "$ROOT/target/release/$binary" ]; then
        install -m 0755 "$ROOT/target/release/$binary" "$STAGE/usr/bin/$binary"
    else
        echo "Expected binary missing: target/release/$binary" >&2
        exit 1
    fi
done

install -m 0755 scripts/veyra-session "$STAGE/usr/bin/veyra-session"
install -m 0644 data/applications/*.desktop "$STAGE/usr/share/applications/"
install -m 0644 data/icons/hicolor/scalable/apps/org.veyra.Doctor.svg "$STAGE/usr/share/icons/hicolor/scalable/apps/org.veyra.Doctor.svg"
install -m 0644 config/dock/default.conf "$STAGE/usr/share/veyra/dock-default.conf"
install -m 0644 config/mako/config "$STAGE/etc/xdg/mako/config"
install -m 0644 config/labwc/rc.xml config/labwc/menu.xml config/labwc/environment "$STAGE/etc/xdg/labwc/"
install -m 0755 config/labwc/autostart "$STAGE/etc/xdg/labwc/autostart"
install -m 0644 config/greetd/config.toml.example "$STAGE/usr/share/veyra/greetd-config.toml.example"
install -m 0644 config/greetd/config.toml.autologin.example "$STAGE/usr/share/veyra/greetd-config.toml.autologin.example"
install -m 0644 README.md "$STAGE/usr/share/doc/veyra-desktop/README.md"
install -m 0644 docs/SHELL-LAYOUT.md "$STAGE/usr/share/doc/veyra-desktop/SHELL-LAYOUT.md"
install -m 0644 docs/VEYRA-DOCTOR.md "$STAGE/usr/share/doc/veyra-desktop/VEYRA-DOCTOR.md"
install -m 0644 docs/PROJECT_OVERVIEW.md "$STAGE/usr/share/doc/veyra-desktop/PROJECT_OVERVIEW.md"
install -m 0644 packaging/third-party-apps.json "$STAGE/usr/share/doc/veyra-desktop/third-party-apps.json"
VEYRA_SUPPLEMENTAL_DOCS_DESTDIR="$STAGE" \
    sh scripts/install-third-party-app-docs.sh \
    packaging/third-party-apps.json packaging/third-party-docs \
    scripts/check-third-party-app-manifest.py

cat > "$STAGE/DEBIAN/control" <<EOF
Package: veyra-desktop
Version: $VERSION
Section: x11
Priority: optional
Architecture: $ARCH
Depends: libgtk-4-1, libgtk4-layer-shell0, libglib2.0-0t64 | libglib2.0-0, libwayland-client0, util-linux
Maintainer: Veyra OS contributors
Description: Veyra desktop applications and Wayland shell
 A lightweight Rust and GTK4 desktop shell prototype for Debian.
 This package supplies Veyra applications and configuration templates;
 it does not install a complete Debian system or configure a login manager.
EOF

dpkg-deb --root-owner-group --build "$STAGE" "$OUTPUT"
printf 'Built package: %s\n' "$OUTPUT"
