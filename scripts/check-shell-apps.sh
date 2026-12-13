#!/bin/sh
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

for app in veyra-panel veyra-dock; do
    if ! grep -q "$app" "$repo_root/config/labwc/autostart"; then
        echo "missing autostart entry for $app" >&2
        exit 1
    fi
done

for desktop_file in org.veyra.Panel.desktop org.veyra.Dock.desktop org.veyra.Installer.desktop org.veyra.Doctor.desktop; do
    if [ ! -s "$repo_root/data/applications/$desktop_file" ]; then
        echo "missing desktop entry: $desktop_file" >&2
        exit 1
    fi
done

if ! grep -q '^libgtk4-layer-shell0$' "$repo_root/config/packages/desktop-base.txt"; then
    echo "GTK4 layer-shell runtime dependency is missing from desktop-base.txt" >&2
    exit 1
fi

grep -q veyra-doctor "$repo_root/packaging/build-deb.sh" || {
    echo "diagnostics binary is missing from Debian packaging" >&2
    exit 1
}

grep -q "data/icons/hicolor/scalable/apps/org.veyra.Doctor.svg" "$repo_root/packaging/build-deb.sh" || {
    echo "original Veyra Diagnostics icon is missing from Debian packaging" >&2
    exit 1
}

grep -q veyra-installer "$repo_root/packaging/build-deb.sh" || {
    echo "installer binary is missing from Debian packaging" >&2
    exit 1
}

echo "Veyra shell and installer integration manifest checks passed."
