#!/bin/sh
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

python3 - "$repo_root/config/greetd" <<'PY'
import sys
import tomllib
from pathlib import Path

directory = Path(sys.argv[1])

def load(name):
    path = directory / name
    with path.open("rb") as config_file:
        return tomllib.load(config_file)

def check_common(config, name):
    terminal = config.get("terminal", {})
    default = config.get("default_session", {})
    if terminal.get("vt") != "next":
        raise SystemExit(f"{name}: expected reviewed 'next' VT setting")
    if default.get("command") != "agreety --cmd /usr/bin/veyra-session":
        raise SystemExit(f"{name}: expected agreety fallback launching labwc")
    if default.get("user") != "_greetd":
        raise SystemExit(f"{name}: expected Debian _greetd greeter account")

normal = load("config.toml.example")
check_common(normal, "password-login template")
if "initial_session" in normal:
    raise SystemExit("password-login template must not enable automatic login")

automatic = load("config.toml.autologin.example")
check_common(automatic, "automatic-login template")
initial = automatic.get("initial_session", {})
if initial.get("command") != "/usr/bin/veyra-session":
    raise SystemExit("automatic-login template must start labwc")
if initial.get("user") != "veyra":
    raise SystemExit("automatic-login template must use the documented username placeholder")
if initial.get("user") == "root":
    raise SystemExit("the desktop must never run as root")

print("greetd TOML syntax and both login-mode checks passed.")
PY
