#!/bin/sh
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

python3 - "$repo_root" <<'PY'
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

root = Path(sys.argv[1])
checks = (
    ("config/labwc/rc.xml", "labwc_config"),
    ("config/labwc/menu.xml", "openbox_menu"),
)

for relative_path, expected_root in checks:
    path = root / relative_path
    document = ET.parse(path)
    actual_root = document.getroot().tag
    if actual_root != expected_root:
        raise SystemExit(
            f"{relative_path}: expected root <{expected_root}>, found <{actual_root}>"
        )

print("labwc XML syntax and root-element checks passed.")
PY
