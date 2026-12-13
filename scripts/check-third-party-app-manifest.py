#!/usr/bin/env python3
"""Validate pinned official Debian packages, source documents, and the Brave APT keyring offline."""

from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path

# Keep release identity, asset bytes, and package identity together. Updating a
# pin requires reviewing the official release metadata and updating this table
# as well as the human-readable manifest.
BRAVE_APT_KEYRING = {
    "url": "https://brave-browser-apt-release.s3.brave.com/brave-browser-archive-keyring.gpg",
    "sha256": "c85e85aa3d1783ffaa649ee8dbbc22af7f87192d304602d37e3018226b394788",
    "size_bytes": 3_724,
}

SUPPLEMENTAL_DOCS = [
    {
        "id": "deckcraft-attribution",
        "repository": "storytold/deckcraft",
        "ref": "99f845c691382f9d6e38d224cd19b617ac49096d",
        "path": "ATTRIBUTION.md",
        "asset": "deckcraft-ATTRIBUTION.md",
        "sha256": "c395395d128256a48f7eee32d8c083f9d4f4f4e0df4cbd224cf6f915c512b0f8",
        "size_bytes": 13_023,
        "destination": "/usr/share/doc/deckcraft/ATTRIBUTION.md",
    }
]

EXPECTED = {
    "wordcraft": {
        "repository": "storytold/wordcraft",
        "tag": "v0.21.0",
        "asset": "wordcraft-0.21.0-linux-x86_64.deb",
        "sha256": "139cc656e75fb1a4c945dece297877d0c24c09138f58e58a0431965ff4b7b356",
        "size_bytes": 176_692_880,
        "package": "wordcraft",
        "version_prefix": "0.21.0",
        "desktop_id": "ai.storyteller.wordcraft.desktop",
        "binary": "wordcraft",
        "license_files": [
            "/usr/share/doc/wordcraft/LICENSE-MIT",
            "/usr/share/doc/wordcraft/LICENSE-APACHE",
            "/usr/share/doc/wordcraft/NOTICE",
            "/usr/share/doc/wordcraft/ATTRIBUTION.md",
        ],
    },
    "gridcraft": {
        "repository": "storytold/gridcraft",
        "tag": "v0.20.0",
        "asset": "gridcraft-0.20.0-linux-x86_64.deb",
        "sha256": "d1ef4643993a770c53bb9b884550dd991c79ba7e8f41174750b8769c6c062958",
        "size_bytes": 64_781_604,
        "package": "gridcraft",
        "version_prefix": "0.20.0",
        "desktop_id": "ai.storyteller.gridcraft.desktop",
        "binary": "gridcraft",
        "license_files": [
            "/usr/share/doc/gridcraft/LICENSE-MIT",
            "/usr/share/doc/gridcraft/LICENSE-APACHE",
            "/usr/share/doc/gridcraft/NOTICE",
            "/usr/share/doc/gridcraft/ATTRIBUTION.md",
        ],
    },
    "deckcraft": {
        "repository": "storytold/deckcraft",
        "tag": "v0.20.0",
        "asset": "deckcraft-0.20.0-linux-x86_64.deb",
        "sha256": "523211d540a89bf9e9750ed08dfe5b00a35a7c33e8b0fba3175d542601be58b7",
        "size_bytes": 112_844_680,
        "package": "deckcraft",
        "version_prefix": "0.20.0",
        "desktop_id": "ai.storyteller.deckcraft.desktop",
        "binary": "deckcraft",
        "license_files": [
            "/usr/share/doc/deckcraft/LICENSE-MIT",
            "/usr/share/doc/deckcraft/LICENSE-APACHE",
            "/usr/share/doc/deckcraft/NOTICE",
            "/usr/share/doc/deckcraft/ATTRIBUTION.md",
        ],
    },
    "bluej": {
        "repository": "k-pet-group/BlueJ-Greenfoot",
        "tag": "BLUEJ-RELEASE-6.0.1",
        "asset": "BlueJ-linux-x64-6.0.1.deb",
        "sha256": "9fc8d2bcd69dc7076e020f060545c3102acf224b432f565513e2dcba8f4a50dc",
        "size_bytes": 303_561_508,
        "package": "bluej",
        "version_prefix": "6.0.1",
        "desktop_id": "bluej.desktop",
        "binary": "bluej",
        "license_files": [
            "/usr/share/doc/BlueJ/LICENSE.txt",
            "/usr/share/doc/BlueJ/THIRDPARTYLICENSE.txt",
        ],
    },
    "brave": {
        "repository": "brave/brave-browser",
        "tag": "v1.101.63",
        "asset": "brave-browser_1.101.63_amd64.deb",
        "sha256": "8db33b1a10e22976d1f5fd5f10de43c9b9c8dc45a2de7fcd271e20e6de650396",
        "size_bytes": 160_674_000,
        "package": "brave-browser",
        "version_prefix": "1.101.63",
        "desktop_id": "brave-browser.desktop",
        "binary": "brave-browser",
        "license_files": [],
        "license_source_url": "https://github.com/brave/brave-browser/blob/v1.101.63/LICENSE",
    },
}


def fail(message: str) -> None:
    raise SystemExit(f"third-party app manifest: {message}")


def main() -> None:
    if len(sys.argv) != 2:
        fail(f"Usage: {Path(sys.argv[0]).name} MANIFEST.json")
    manifest_path = Path(sys.argv[1])
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        fail(f"could not read JSON manifest: {error}")

    if not isinstance(manifest, dict):
        fail("top-level JSON value must be an object")
    if manifest.get("schema_version") != 1:
        fail("unsupported schema_version")
    if manifest.get("target_architecture") != "amd64" or manifest.get("debian_suite") != "trixie":
        fail("the current official package profile must target Debian 13 amd64")

    apps = manifest.get("apps")
    if not isinstance(apps, list):
        fail("apps must be a list")
    if any(not isinstance(app, dict) for app in apps):
        fail("every app entry must be an object")
    actual_ids = [app.get("id") for app in apps]
    if any(not isinstance(app_id, str) for app_id in actual_ids):
        fail("every app entry must have a string id")
    if set(actual_ids) != set(EXPECTED) or len(actual_ids) != len(EXPECTED):
        fail(f"expected one each of {', '.join(EXPECTED)}; got {actual_ids}")

    seen_packages: set[str] = set()
    seen_desktop_ids: set[str] = set()
    for app in apps:
        app_id = app["id"]
        expected = EXPECTED[app_id]
        for key, expected_value in expected.items():
            if app.get(key) != expected_value:
                fail(f"{app_id}: {key} differs from the reviewed official release pin")

        for key in ("name", "license"):
            if not isinstance(app.get(key), str) or not app[key].strip():
                fail(f"{app_id}: missing string field {key}")
        if not re.fullmatch(r"[a-z0-9][a-z0-9+.-]*", app["package"]):
            fail(f"{app_id}: invalid Debian package name")
        if not re.fullmatch(r"[0-9a-f]{64}", app["sha256"]):
            fail(f"{app_id}: sha256 must be 64 lowercase hex characters")
        if type(app["size_bytes"]) is not int or app["size_bytes"] <= 0:
            fail(f"{app_id}: invalid size_bytes")
        if not re.fullmatch(r"[A-Za-z0-9_.-]+", app["asset"]):
            fail(f"{app_id}: unsafe release asset filename")
        if not app["desktop_id"].endswith(".desktop") or "/" in app["desktop_id"]:
            fail(f"{app_id}: invalid desktop file ID")
        if app["package"] in seen_packages or app["desktop_id"] in seen_desktop_ids:
            fail(f"{app_id}: package and desktop IDs must be unique")
        seen_packages.add(app["package"])
        seen_desktop_ids.add(app["desktop_id"])

        license_files = app.get("license_files")
        if not isinstance(license_files, list):
            fail(f"{app_id}: license_files must be a list")
        if not license_files and app_id != "brave":
            fail(f"{app_id}: expected explicit package license/notice paths")
        if app_id == "brave" and app.get("license_source_url") != expected["license_source_url"]:
            fail("brave: missing or changed pinned upstream MPL-2.0 license source URL")
        if any(
            not isinstance(path, str)
            or not path.startswith("/")
            or ".." in Path(path).parts
            for path in license_files
        ):
            fail(f"{app_id}: license paths must be absolute package paths without traversal")

    if manifest.get("brave_apt_keyring") != BRAVE_APT_KEYRING:
        fail("Brave APT keyring URL, size or SHA-256 differs from the reviewed pin")
    if manifest.get("supplemental_docs") != SUPPLEMENTAL_DOCS:
        fail("supplemental attribution documents differ from their reviewed upstream source pins")

    # The repository carries this small, pinned legal document in the Veyra
    # package so the live ISO is self-contained even before optional apps are
    # installed. Container-side verification may not mount the source tree.
    repository_root = Path(__file__).resolve().parent.parent
    for document in SUPPLEMENTAL_DOCS:
        bundled_document = (
            repository_root / "packaging" / "third-party-docs" / document["asset"]
        )
        if (repository_root / "packaging").is_dir():
            if not bundled_document.is_file():
                fail(f"{document['id']}: bundled pinned source document is missing")
            contents = bundled_document.read_bytes()
            actual_sha256 = hashlib.sha256(contents).hexdigest()
            if len(contents) != document["size_bytes"] or actual_sha256 != document["sha256"]:
                fail(f"{document['id']}: bundled source document differs from its upstream pin")

    openjdk = manifest.get("openjdk")
    if not isinstance(openjdk, dict):
        fail("openjdk must be an object")
    if (
        openjdk.get("package") != "default-jdk"
        or openjdk.get("source") != "Debian 13 Trixie APT archive"
    ):
        fail("OpenJDK must remain the Debian 13 default-jdk package")

    print(
        "Manifest structure and reviewed official release pins are valid. "
        "Downloaded app packages, the supplemental attribution document, and the Brave keyring "
        "still require the preparation script's size and SHA-256 checks."
    )


if __name__ == "__main__":
    main()
