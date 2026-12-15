#!/usr/bin/env bash
# Verify pinned official packages in a clean Debian 13 container, including APT
# dependency resolution, package notices, Veyra's GIO application discovery and
# launch requests, basic GUI startup, OpenJDK, and per-app resource sampling.
set -euo pipefail

ROOT=$(cd -- "$(dirname -- "$0")/.." && pwd)
PACKAGE_DIR=${VEYRA_THIRD_PARTY_DIR:-"$ROOT/target/third-party-apps"}
REPORT_DIR="$PACKAGE_DIR/integration-report"
LOG="$REPORT_DIR/container-install-and-launch.log"
mkdir -p "$REPORT_DIR"

command -v docker >/dev/null 2>&1 || { echo "docker is required for the clean Debian integration test." >&2; exit 127; }
sh "$ROOT/scripts/prepare-third-party-apps.sh" \
    > >(tee "$REPORT_DIR/package-download-and-verification.log") 2>&1

set +e
docker run --rm --pull=always \
    --volume "$PACKAGE_DIR:/packages:ro" \
    --volume "$REPORT_DIR:/tmp/veyra-report" \
    --volume "$ROOT/packaging/third-party-apps.json:/tmp/third-party-apps.json:ro" \
    --volume "$ROOT/scripts/test-third-party-apps-in-container.sh:/tmp/test-third-party-apps.sh:ro" \
    --volume "$ROOT/scripts/install-third-party-app-docs.sh:/tmp/install-third-party-app-docs.sh:ro" \
    --volume "$ROOT/scripts/check-third-party-app-manifest.py:/tmp/check-third-party-app-manifest.py:ro" \
    --volume "$ROOT/scripts/configure-brave-apt-source.sh:/tmp/configure-brave-apt-source.sh:ro" \
    --volume "$ROOT/crates/veyra-launcher-core:/tmp/launcher-core:ro" \
    debian:trixie-slim bash /tmp/test-third-party-apps.sh \
    > >(tee "$LOG") 2>&1
status=$?
set -e
if [ "$status" -ne 0 ]; then
    keyring="$PACKAGE_DIR/brave-browser-archive-keyring.gpg"
    if [ -s "$keyring" ]; then
        keyring_size=$(wc -c < "$keyring" | tr -d ' ')
        keyring_sha=$(sha256sum "$keyring" | awk '{print $1}')
        printf 'BRAVE_KEYRING_FAILURE_CONTEXT SIZE_BYTES=%s SHA256=%s\n' \
            "$keyring_size" "$keyring_sha" >&2
    fi
    echo "Optional-app integration failed (status $status); diagnostics retained at $REPORT_DIR." >&2
    exit "$status"
fi

echo "Optional-app installation and launch checks passed. Report: $REPORT_DIR/THIRD-PARTY-INTEGRATION-REPORT.txt"
