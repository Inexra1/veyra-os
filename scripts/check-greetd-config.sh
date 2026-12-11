#!/bin/sh
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

python3 - "$repo_root/config/greetd/config.toml.example" <<'PY'
import sys
import tomllib
from pathlib import Path

path = Path(sys.argv[1])
with path.open("rb") as config_file:
    config = tomllib.load(config_file)

terminal = config.get("terminal", {})
session = config.get("default_session", {})

if terminal.get("vt") != "next":
    raise SystemExit("greetd template must use the reviewed 'next' VT setting")
if session.get("command") != "agreety --cmd labwc":
    raise SystemExit("greetd template must launch the bundled greeter and labwc")
if session.get("user") != "_greetd":
    raise SystemExit("greetd template must use Debian's _greetd service account")
if "initial_session" in config:
    raise SystemExit("automatic login is not allowed in the default template")

print("greetd TOML syntax and safety checks passed.")
PY
