#!/usr/bin/env bash
set -euo pipefail

MANIFEST=/tmp/third-party-apps.json
REPORT=/tmp/veyra-report/THIRD-PARTY-INTEGRATION-REPORT.txt
: > "$REPORT"

log() {
    printf '%s\n' "$*" | tee -a "$REPORT"
}

run_logged() {
    "$@" 2>&1 | tee -a "$REPORT"
}

log "VEYRA_THIRD_PARTY_INTEGRATION"
log "Base image: Debian 13 Trixie (debian:trixie-slim)"
log "Install mode: pinned official local .deb files, Debian dependencies and Brave's source-scoped stable APT repository"
log ""

run_logged apt-get update
DEBIAN_FRONTEND=noninteractive run_logged apt-get install --yes \
    default-jdk gcc pkg-config libglib2.0-dev python3 desktop-file-utils \
    xvfb xauth dbus-daemon procps util-linux time fonts-dejavu-core \
    mesa-vulkan-drivers libegl1 libgl1 libgbm1 libgtk-3-0t64 libnss3 libasound2t64

[ -s /packages/brave-browser-archive-keyring.gpg ] || {
    log "FAIL: prepared Brave repository keyring is missing."
    exit 1
}
python3 - "$MANIFEST" /packages/brave-browser-archive-keyring.gpg <<'PY' | tee -a "$REPORT"
import hashlib
import json
import pathlib
import sys

with open(sys.argv[1], encoding="utf-8") as stream:
    expected = json.load(stream)["brave_apt_keyring"]
keyring = pathlib.Path(sys.argv[2]).read_bytes()
actual_sha = hashlib.sha256(keyring).hexdigest()
if len(keyring) != expected["size_bytes"] or actual_sha != expected["sha256"]:
    raise SystemExit("Brave APT keyring size or SHA-256 does not match the reviewed pin")
print(f"BRAVE_REPOSITORY_KEYRING_SIZE={len(keyring)} SHA256={actual_sha}")
PY
sh /tmp/configure-brave-apt-source.sh /packages/brave-browser-archive-keyring.gpg
run_logged apt-get update
log "Overriding the minimal image's dpkg documentation exclusion for the vendor install:"
DEBIAN_FRONTEND=noninteractive run_logged apt-get \
    -o 'Dpkg::Options::=--path-include=/usr/share/doc/*' \
    install --yes \
    /packages/wordcraft.deb /packages/gridcraft.deb /packages/deckcraft.deb \
    /packages/bluej.deb /packages/brave.deb
sh /tmp/install-third-party-app-docs.sh \
    "$MANIFEST" /packages /tmp/check-third-party-app-manifest.py

for command_name in wordcraft gridcraft deckcraft bluej brave-browser; do
    command -v "$command_name" >/dev/null 2>&1 || {
        log "FAIL: required application executable is missing: $command_name"
        exit 1
    }
done

python3 - "$MANIFEST" <<'PY' | tee -a "$REPORT"
import json
import os
import shutil
import subprocess
import sys

with open(sys.argv[1], encoding="utf-8") as stream:
    manifest = json.load(stream)

print("Installed official package metadata and dependency declarations:")
for app in manifest["apps"]:
    package = app["package"]
    version = subprocess.check_output(
        ["dpkg-query", "--show", "--showformat=${Version}", package], text=True
    ).strip()
    architecture = subprocess.check_output(
        ["dpkg-query", "--show", "--showformat=${Architecture}", package], text=True
    ).strip()
    if architecture != "amd64" or not version.startswith(app["version_prefix"]):
        raise SystemExit(f"{package}: installed version/architecture mismatch: {version}/{architecture}")
    control = subprocess.check_output(
        ["dpkg-deb", "--field", f"/packages/{app['id']}.deb"], text=True
    )
    if f"Package: {package}\n" not in control:
        raise SystemExit(f"{app['id']}: downloaded control package name mismatch")
    depends = subprocess.check_output(
        ["dpkg-deb", "--field", f"/packages/{app['id']}.deb", "Depends"], text=True
    ).strip()
    recommends = subprocess.run(
        ["dpkg-deb", "--field", f"/packages/{app['id']}.deb", "Recommends"],
        text=True,
        capture_output=True,
        check=False,
    ).stdout.strip()
    package_path = f"/packages/{app['id']}.deb"
    digest = subprocess.check_output(["sha256sum", package_path], text=True).split()[0]
    print(f"PACKAGE={package} VERSION={version} ARCH={architecture}")
    print(f"SHA256={digest}")
    print(f"Depends: {depends or '(none)'}")
    print(f"Recommends: {recommends or '(none)'}")
    if app.get("license_source_url"):
        print("LICENSE_SOURCE_URL=" + app["license_source_url"])
    for path in app["license_files"]:
        resolved_path = path
        if not os.path.isfile(resolved_path) and os.path.isfile(path + ".gz"):
            resolved_path = path + ".gz"
        if not os.path.isfile(resolved_path):
            doc_root = os.path.dirname(path)
            available = []
            for root, _, files in os.walk(doc_root):
                available.extend(os.path.relpath(os.path.join(root, name), doc_root) for name in files)
            package_files = subprocess.check_output(
                ["dpkg-deb", "--contents", f"/packages/{app['id']}.deb"], text=True
            )
            package_doc_entries = [line.strip() for line in package_files.splitlines() if "/usr/share/doc/" in line]
            print(f"AVAILABLE_LICENSE_FILES={package}:{sorted(available)}")
            print(f"PACKAGE_DOC_ENTRIES={app['id']}:{package_doc_entries}")
            raise SystemExit(f"{package}: required upstream license/notice file missing: {path}")
        print(f"LICENSE_OR_NOTICE={resolved_path}")
    desktop_path = f"/usr/share/applications/{app['desktop_id']}"
    if not os.path.isfile(desktop_path):
        raise SystemExit(f"{package}: desktop entry missing: {desktop_path}")
    subprocess.run(["desktop-file-validate", desktop_path], check=True)
    print(f"DESKTOP_ENTRY_VALID={app['desktop_id']}")
    binary = shutil.which(app["binary"])
    if binary is None:
        raise SystemExit(f"{package}: executable is not in PATH: {app['binary']}")
    print(f"LAUNCH_BINARY={binary}")
PY

log ""
log "APT resolved Debian dependencies and Brave's brave-keyring package from the official stable source."
log "OpenJDK version and compile/run smoke test:"
run_logged java -version
JAVA_TEST_DIR=/tmp/veyra-java-smoke
mkdir -p "$JAVA_TEST_DIR"
cat > "$JAVA_TEST_DIR/VeyraHello.java" <<'JAVA'
public final class VeyraHello {
    public static void main(String[] args) {
        System.out.println("VEYRA_OPENJDK_SMOKE=PASS");
    }
}
JAVA
javac -d "$JAVA_TEST_DIR" "$JAVA_TEST_DIR/VeyraHello.java"
run_logged java -cp "$JAVA_TEST_DIR" VeyraHello

useradd --create-home --shell /bin/bash veyra-app-test
APP_UID=$(id -u veyra-app-test)
APP_HOME=$(getent passwd veyra-app-test | cut -d: -f6)
RUNTIME_DIR="/run/user/$APP_UID"
mkdir -p "$RUNTIME_DIR"
chmod 0700 "$RUNTIME_DIR"
chown "$APP_UID:$APP_UID" "$RUNTIME_DIR"
chown -R "$APP_UID:$APP_UID" "$APP_HOME"

cc -std=c11 -Wall -Wextra -Werror -Wpedantic \
    $(pkg-config --cflags gio-2.0) \
    /tmp/launcher-core/c/app_catalog.c \
    /tmp/launcher-core/tests/app_catalog_integration_test.c \
    -o /tmp/veyra-app-catalog-integration \
    $(pkg-config --libs gio-2.0)

mapfile -t desktop_ids < <(python3 - "$MANIFEST" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as stream:
    for app in json.load(stream)["apps"]:
        print(app["desktop_id"])
PY
)

log ""
log "Veyra GIO application-discovery checks (as an unprivileged desktop user):"
runuser -u veyra-app-test -- env \
    HOME="$APP_HOME" XDG_RUNTIME_DIR="$RUNTIME_DIR" \
    GSETTINGS_BACKEND=memory NO_AT_BRIDGE=1 GTK_A11Y=none \
    dbus-run-session -- xvfb-run --auto-servernum \
    /tmp/veyra-app-catalog-integration --check "${desktop_ids[@]}" \
    2>&1 | tee -a "$REPORT"

log ""
log "Veyra GIO launch requests (each held in a temporary Xvfb/DBus session for 2 seconds):"
for desktop_id in "${desktop_ids[@]}"; do
    runuser -u veyra-app-test -- env \
        HOME="$APP_HOME" XDG_RUNTIME_DIR="$RUNTIME_DIR" \
        GSETTINGS_BACKEND=memory NO_AT_BRIDGE=1 GTK_A11Y=none \
        dbus-run-session -- xvfb-run --auto-servernum \
        /tmp/veyra-app-catalog-integration --launch "$desktop_id" 2 \
        2>&1 | tee -a "$REPORT"
    pkill -u veyra-app-test 2>/dev/null || true
done

run_gui_smoke() {
    local app_id=$1
    local binary=$2
    local metric_file="/tmp/veyra-$app_id-resource.txt"
    local log_file="/tmp/veyra-$app_id-gui.log"
    local status=0

    log "GUI_SMOKE_BEGIN=$app_id command=$binary duration=12s"
    set +e
    runuser -u veyra-app-test -- env \
        HOME="$APP_HOME" XDG_RUNTIME_DIR="$RUNTIME_DIR" \
        GSETTINGS_BACKEND=memory NO_AT_BRIDGE=1 GTK_A11Y=none \
        LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 \
        dbus-run-session -- xvfb-run --auto-servernum \
        /usr/bin/time -f "APP=$app_id elapsed=%E max_rss_kB=%M exit=%x" -o "$metric_file" \
        /usr/bin/timeout --signal=TERM --kill-after=4s 12s "$binary" \
        >"$log_file" 2>&1
    status=$?
    set -e
    cat "$log_file" | tee -a "$REPORT"
    if [ -f "$metric_file" ]; then
        cat "$metric_file" | tee -a "$REPORT"
    fi
    if [ "$status" -ne 124 ]; then
        log "FAIL: $app_id exited before the GUI smoke-test timeout (status=$status)."
        return 1
    fi
    log "GUI_SMOKE_RESULT=$app_id sustained a live process for the 12-second smoke interval."
    pkill -u veyra-app-test 2>/dev/null || true
}

for app_id in wordcraft gridcraft deckcraft bluej; do
    binary=$(python3 - "$MANIFEST" "$app_id" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as stream:
    print(next(app["binary"] for app in json.load(stream)["apps"] if app["id"] == sys.argv[2]))
PY
)
    run_gui_smoke "$app_id" "$binary"
done

log ""
log "Brave headless renderer, desktop entry installation and process resource test:"
brave_output="$REPORT.brave-dom"
set +e
runuser -u veyra-app-test -- env \
    HOME="$APP_HOME" XDG_RUNTIME_DIR="$RUNTIME_DIR" \
    GSETTINGS_BACKEND=memory NO_AT_BRIDGE=1 GTK_A11Y=none \
    dbus-run-session -- /usr/bin/time \
    -f 'APP=brave elapsed=%E max_rss_kB=%M exit=%x' -o /tmp/veyra-brave-resource.txt \
    /usr/bin/timeout --signal=TERM --kill-after=4s 45s \
    brave-browser --headless --no-sandbox --disable-gpu --disable-dev-shm-usage \
    --no-first-run --disable-extensions \
    --user-data-dir="$APP_HOME/.local/share/veyra-brave-smoke" \
    --dump-dom 'data:text/html,<title>Veyra%20Browser%20Smoke</title><p>ready</p>' \
    >"$brave_output" 2>&1
brave_status=$?
set -e
cat "$brave_output" | tee -a "$REPORT"
cat /tmp/veyra-brave-resource.txt | tee -a "$REPORT"
if ! grep -q 'Veyra Browser Smoke' "$brave_output"; then
    log "FAIL: Brave did not render the local smoke-test document (exit=$brave_status)."
    grep -E 'FATAL:|ERROR:|Veyra Browser Smoke|Command exited' "$brave_output" | tail -n 30 | tee -a "$REPORT" || true
    exit 1
fi
if [ "$brave_status" -ne 0 ] && [ "$brave_status" -ne 124 ]; then
    log "FAIL: Brave renderer exited with unexpected status $brave_status after producing its HTML output."
    exit 1
fi
if [ "$brave_status" -eq 124 ]; then
    log "BRAVE_RENDER_RESULT=DOM produced before a lingering headless process was terminated by the timeout."
else
    log "BRAVE_RENDER_RESULT=DOM produced and headless process exited successfully."
fi

log ""
log "Installed Brave APT/keyring side effects (if any):"
find /etc/apt -maxdepth 4 \( -iname '*brave*' -o -iname '*brave-browser*' \) -print 2>/dev/null | tee -a "$REPORT" || true
for source in /etc/apt/sources.list.d/*brave* /etc/apt/sources.list.d/*Brave*; do
    [ -f "$source" ] || continue
    log "BRAVE_APT_SOURCE=$source"
    cat "$source" | tee -a "$REPORT"
    awk '
        tolower($0) ~ /^[[:space:]]*signed-by:[[:space:]]*[^[:space:]]+/ { found = 1 }
        tolower($0) ~ /^[[:space:]]*deb(-src)?[[:space:]]+\[/ && tolower($0) ~ /signed-by[[:space:]]*=/ { found = 1 }
        END { exit !found }
    ' "$source" || {
        log "FAIL: Brave added an APT source without a source-scoped Signed-By field."
        exit 1
    }
done
if [ -e /etc/apt/trusted.gpg.d/brave-browser-release.gpg ] \
    || [ -L /etc/apt/trusted.gpg.d/brave-browser-release.gpg ]; then
    log "FAIL: Brave's signing key remains globally trusted; expected only the source-scoped Signed-By key."
    exit 1
fi
log "BRAVE_KEYRING_SCOPE=repository-only"

log ""
log "Installed package versions and Debian OpenJDK package:"
run_logged dpkg-query --show --showformat='${Package}\t${Version}\t${Architecture}\n' \
    default-jdk wordcraft gridcraft deckcraft bluej brave-browser brave-keyring
log "VEYRA_THIRD_PARTY_INTEGRATION_RESULT=PASS"
log "NOTE=This clean-container test validates package installation, notices, GIO desktop discovery/launch requests, basic process startup and resource samples. It does not validate full interactive document workflows or physical-hardware graphics."
