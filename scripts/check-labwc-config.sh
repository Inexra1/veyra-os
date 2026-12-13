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

rc_tree = ET.parse(root / "config/labwc/rc.xml").getroot()
desktops = rc_tree.find("desktops")
if desktops is None or desktops.get("number") != "4":
    raise SystemExit("rc.xml: expected four configured workspaces")

names = [node.text for node in desktops.findall("./names/name")]
if names != ["Home", "Work", "Study", "Extra"]:
    raise SystemExit(f"rc.xml: unexpected workspace names: {names}")

bindings = {
    keybind.get("key"): [
        (action.get("name"), action.get("to"), action.get("follow"))
        for action in keybind.findall("action")
    ]
    for keybind in rc_tree.findall("./keyboard/keybind")
}
for index in range(1, 5):
    if ("GoToDesktop", str(index), None) not in bindings.get(f"W-{index}", []):
        raise SystemExit(f"rc.xml: missing Super+{index} workspace switch binding")
    if ("SendToDesktop", str(index), "no") not in bindings.get(f"W-S-{index}", []):
        raise SystemExit(f"rc.xml: missing Super+Shift+{index} window move binding")

for key, command in {
    "W-F2": "veyra-monitor",
    "W-F3": "foot -e veyra-doctor",
}.items():
    actions = bindings.get(key, [])
    if not any(name == "Execute" for name, _, _ in actions):
        raise SystemExit(f"rc.xml: missing {key} Veyra utility shortcut")
    keybind = rc_tree.find(f"./keyboard/keybind[@key='{key}']")
    execute = keybind.find("action") if keybind is not None else None
    if execute is None or execute.get("command") != command:
        raise SystemExit(f"rc.xml: {key} must execute {command}")

print("labwc XML syntax, workspace and Veyra utility shortcut checks passed.")
PY
