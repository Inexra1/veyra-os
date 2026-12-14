#!/usr/bin/env python3
"""Drive and capture Veyra Monitor using QMP pointer and HMP keyboard input."""
from __future__ import annotations

import json
import re
import socket
import subprocess
import sys
import time
from pathlib import Path


class QemuMonitor:
    def __init__(self, path: Path) -> None:
        self.socket = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.socket.settimeout(10)
        self.socket.connect(str(path))
        self._read_prompt()

    def _read_prompt(self, timeout: float = 10.0) -> str:
        self.socket.settimeout(timeout)
        data = bytearray()
        deadline = time.monotonic() + timeout
        while b"(qemu)" not in data:
            if time.monotonic() >= deadline:
                raise RuntimeError("timed out waiting for QEMU monitor prompt")
            try:
                chunk = self.socket.recv(4096)
            except socket.timeout as error:
                raise RuntimeError("timed out reading QEMU monitor") from error
            if not chunk:
                raise RuntimeError("QEMU monitor closed")
            data.extend(chunk)
        return data.decode(errors="replace")

    def command(self, command: str) -> str:
        self.socket.sendall(command.encode() + b"\n")
        return self._read_prompt()

    def key(self, key: str) -> None:
        self.command(f"sendkey {key}")

    def text(self, text: str) -> None:
        for character in text:
            if character.islower() or character.isdigit():
                self.key(character)
            elif character == "-":
                self.key("minus")
            elif character == " ":
                self.key("spc")
            else:
                raise ValueError(f"unsupported test key: {character!r}")

    def screenshot(self, path: Path) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        self.command(f"screendump {path}")
        if not path.is_file() or path.stat().st_size < 1024:
            raise RuntimeError(f"QEMU screenshot was not created: {path}")

    def close(self) -> None:
        self.socket.close()


class QemuInput:
    """Send deterministic absolute pointer events through QEMU's QMP socket."""

    def __init__(self, path: Path) -> None:
        self.socket = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.socket.settimeout(10)
        self.socket.connect(str(path))
        self.reader = self.socket.makefile("r", encoding="utf-8")
        self._read_message()
        self._execute({"execute": "qmp_capabilities"})

    def _read_message(self) -> dict[str, object]:
        line = self.reader.readline()
        if not line:
            raise RuntimeError("QEMU QMP socket closed")
        return json.loads(line)

    def _execute(self, command: dict[str, object]) -> dict[str, object]:
        self.socket.sendall(json.dumps(command).encode() + b"\r\n")
        while True:
            response = self._read_message()
            if "return" in response:
                return response
            if "error" in response:
                raise RuntimeError(f"QMP command failed: {response['error']}")

    def click(self, x: int, y: int, width: int = 1280, height: int = 800) -> None:
        ax = round(x * 32767 / (width - 1))
        ay = round(y * 32767 / (height - 1))
        # Move first so GTK/labwc see the pointer position, then press and
        # release as separate events. A single batched move+down+up can be too
        # fast for GTK to treat as a click on Wayland.
        self._execute({"execute": "input-send-event", "arguments": {"events": [
            {"type": "abs", "data": {"axis": "x", "value": ax}},
            {"type": "abs", "data": {"axis": "y", "value": ay}},
        ]}})
        time.sleep(0.05)
        self._execute({"execute": "input-send-event", "arguments": {"events": [
            {"type": "btn", "data": {"down": True, "button": "left"}},
        ]}})
        time.sleep(0.05)
        self._execute({"execute": "input-send-event", "arguments": {"events": [
            {"type": "btn", "data": {"down": False, "button": "left"}},
        ]}})

    def close(self) -> None:
        self.socket.close()


def serial_text(path: Path) -> str:
    return path.read_text(errors="replace") if path.exists() else ""


def wait_for_line(path: Path, pattern: str, timeout: float = 20.0) -> str:
    deadline = time.monotonic() + timeout
    compiled = re.compile(pattern)
    while time.monotonic() < deadline:
        text = serial_text(path)
        lines = [line for line in text.splitlines() if compiled.search(line)]
        if lines:
            return lines[-1]
        time.sleep(0.2)
    raise RuntimeError(f"timed out waiting for serial marker /{pattern}/")


def wait_state(
    serial: Path,
    query: str,
    sort: str,
    previous_count: int,
    timeout: float = 10.0,
) -> tuple[dict[str, str], int]:
    expected_query = "<empty>" if not query else query
    started = time.monotonic()
    deadline = started + timeout
    while time.monotonic() < deadline:
        lines = [
            line for line in serial_text(serial).splitlines()
            if line.startswith("VEYRA_MONITOR_UI_STATE ")
        ]
        if len(lines) > previous_count:
            for line in reversed(lines[previous_count:]):
                fields = dict(re.findall(r"([a-z_]+)=([^ ]*)", line))
                if fields.get("query") == expected_query and fields.get("sort") == sort:
                    elapsed_ms = int((time.monotonic() - started) * 1000)
                    print(
                        f"INTERACTION_LATENCY query={expected_query!r} sort={sort} "
                        f"until_next_snapshot_ms={elapsed_ms}"
                    )
                    if elapsed_ms > 3000:
                        raise AssertionError(
                            f"UI state response exceeded 3000 ms: {elapsed_ms} ms"
                        )
                    return fields, len(lines)
        time.sleep(0.2)
    raise RuntimeError(
        f"no new monitor state for query={expected_query!r}, sort={sort}; "
        f"recent states: {serial_text(serial)[-2500:]}"
    )


def wait_for_window_allocation(
    serial: Path,
    previous_count: int,
    timeout: float = 15.0,
) -> tuple[dict[str, str], int]:
    """Wait until GTK has mapped and allocated the real top-level window."""
    deadline = time.monotonic() + timeout
    last_state: dict[str, str] = {}
    while time.monotonic() < deadline:
        lines = [
            line for line in serial_text(serial).splitlines()
            if line.startswith("VEYRA_MONITOR_UI_STATE ")
        ]
        for line in reversed(lines[previous_count:]):
            fields = dict(re.findall(r"([a-z_]+)=([^ ]*)", line))
            last_state = fields
            try:
                width = int(fields.get("window_width", "0"))
                height = int(fields.get("window_height", "0"))
            except ValueError:
                continue
            if width > 0 and height > 0:
                print(
                    f"PASS GTK top-level window allocated: {width}x{height}",
                    flush=True,
                )
                return fields, len(lines)
        time.sleep(0.2)
    raise RuntimeError(
        "GTK Monitor process and sampler started, but its top-level window "
        f"was never mapped/allocated within {timeout:.0f}s; last state={last_state}"
    )


def wait_for_window_resize(
    serial: Path,
    previous_count: int,
    original_width: int,
    original_height: int,
    timeout: float = 10.0,
) -> tuple[dict[str, str], int]:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        lines = [
            line for line in serial_text(serial).splitlines()
            if line.startswith("VEYRA_MONITOR_UI_STATE ")
        ]
        for line in reversed(lines[previous_count:]):
            fields = dict(re.findall(r"([a-z_]+)=([^ ]*)", line))
            try:
                width = int(fields["window_width"])
                height = int(fields["window_height"])
            except (KeyError, ValueError):
                continue
            if abs(width - original_width) >= 8 or abs(height - original_height) >= 8:
                return fields, len(lines)
        time.sleep(0.2)
    raise RuntimeError(
        "Monitor window allocation did not change after resize input; "
        f"initial={original_width}x{original_height}; "
        f"recent states: {serial_text(serial)[-2500:]}"
    )


def capture(monitor: QemuMonitor, screenshots: Path, name: str) -> str:
    image = screenshots / f"{name}.ppm"
    monitor.screenshot(image)
    result = subprocess.run(
        ["tesseract", str(image), "stdout", "--psm", "6"],
        check=True,
        capture_output=True,
        text=True,
    )
    text_path = screenshots / f"{name}.txt"
    text_path.write_text(result.stdout)
    print(f"SCREENSHOT {image.name} ({image.stat().st_size} bytes)")
    print(f"OCR {text_path.name}: {result.stdout.strip().replace(chr(10), ' | ')}")
    return result.stdout

def wait_for_screen_text(
    monitor: QemuMonitor,
    screenshots: Path,
    name: str,
    required_text: str,
    timeout: float = 8.0,
) -> str:
    """Wait for GTK to paint a state already reported by its UI callback."""
    deadline = time.monotonic() + timeout
    latest = ""
    while time.monotonic() < deadline:
        latest = capture(monitor, screenshots, name)
        if required_text in latest:
            print(f"PASS GTK frame painted expected text: {required_text!r}")
            return latest
        time.sleep(0.25)
    raise AssertionError(
        f"GTK did not paint {required_text!r} within {timeout:.1f}s; "
        f"last screenshot OCR={latest!r}"
    )


def set_query(monitor: QemuMonitor, pointer: QemuInput, query: str) -> None:
    pointer.click(545, 474)
    monitor.key("ctrl-a")
    if query:
        monitor.text(query)
    else:
        # Ctrl+A selects existing text; Backspace is needed to actually clear it.
        monitor.key("backspace")


SORT_LABELS = (
    "Memory (high to low)",
    "Memory (low to high)",
    "PID (low to high)",
    "PID (high to low)",
)


def ppm_size(image: Path) -> tuple[int, int]:
    """Return (width, height) for a P6 PPM image."""
    data = image.read_bytes()
    if not data.startswith(b"P6"):
        return (1280, 800)
    index = 2
    tokens: list[bytes] = []
    while len(tokens) < 3 and index < len(data):
        if data[index:index + 1] == b"#":
            newline = data.find(b"\n", index)
            if newline < 0:
                return (1280, 800)
            index = newline + 1
            continue
        if data[index:index + 1] in b" \t\r\n":
            index += 1
            continue
        end = index
        while end < len(data) and data[end:end + 1] not in b" \t\r\n":
            end += 1
        tokens.append(data[index:end])
        index = end
    if len(tokens) < 3:
        return (1280, 800)
    try:
        return (int(tokens[0]), int(tokens[1]))
    except ValueError:
        return (1280, 800)


def ocr_tsv(image: Path) -> list[dict[str, str]]:
    result = subprocess.run(
        ["tesseract", str(image), "stdout", "--psm", "6", "tsv"],
        check=True,
        capture_output=True,
        text=True,
    )
    rows: list[dict[str, str]] = []
    lines = result.stdout.splitlines()
    if not lines:
        return rows
    header = lines[0].split("\t")
    for line in lines[1:]:
        parts = line.split("\t")
        if len(parts) != len(header):
            continue
        rows.append(dict(zip(header, parts)))
    return rows


def find_line_boxes(image: Path) -> list[tuple[int, int, int, int, str]]:
    """Return (left, top, width, height, line_text) for each OCR line."""
    grouped: dict[tuple[str, str, str, str], dict[str, object]] = {}
    for row in ocr_tsv(image):
        text = str(row.get("text", "")).strip()
        if not text:
            continue
        try:
            conf = float(row.get("conf", "-1"))
        except ValueError:
            continue
        if conf < 15:
            continue
        key = (
            str(row.get("page_num", "")),
            str(row.get("block_num", "")),
            str(row.get("par_num", "")),
            str(row.get("line_num", "")),
        )
        try:
            left = int(float(row["left"]))
            top = int(float(row["top"]))
            width = int(float(row["width"]))
            height = int(float(row["height"]))
        except (KeyError, ValueError):
            continue
        entry = grouped.setdefault(
            key,
            {
                "left": left,
                "top": top,
                "right": left + width,
                "bottom": top + height,
                "words": [],
            },
        )
        entry["left"] = min(int(entry["left"]), left)
        entry["top"] = min(int(entry["top"]), top)
        entry["right"] = max(int(entry["right"]), left + width)
        entry["bottom"] = max(int(entry["bottom"]), top + height)
        words = entry["words"]
        assert isinstance(words, list)
        words.append(text)
    result: list[tuple[int, int, int, int, str]] = []
    for entry in grouped.values():
        words = entry["words"]
        assert isinstance(words, list)
        line_text = " ".join(str(word) for word in words)
        result.append(
            (
                int(entry["left"]),
                int(entry["top"]),
                int(entry["right"]) - int(entry["left"]),
                int(entry["bottom"]) - int(entry["top"]),
                line_text,
            )
        )
    return result


def locate_dropdown_button(
    image: Path,
    screen_width: int = 1280,
    screen_height: int = 800,
) -> tuple[int, int]:
    """Locate the sort DropDown button center from a screenshot.

    Falls back to a position derived from the centered 620px Monitor window
    when OCR cannot find the sort label.
    """
    candidates: list[tuple[int, int, int, int]] = []
    for row in ocr_tsv(image):
        text = str(row.get("text", "")).strip()
        if not text:
            continue
        try:
            conf = float(row.get("conf", "-1"))
        except ValueError:
            continue
        if conf < 10:
            continue
        normalized = text.lower().strip("()[]{}|,.:;")
        # The sort button label starts with "Memory" or "PID".
        if normalized not in {"memory", "pid"}:
            continue
        try:
            left = int(float(row["left"]))
            top = int(float(row["top"]))
            width = int(float(row["width"]))
            height = int(float(row["height"]))
        except (KeyError, ValueError):
            continue
        # The dropdown is on the right side of the Monitor window, not the
        # "Memory 0.42 / 3.83 GiB" metric row on the left.
        if left < screen_width // 3:
            continue
        if top < 120 or top > screen_height - 120:
            continue
        # Aim inside the dropdown button: the matched word is near the label
        # start, so offset to the right to land safely on the button.
        candidates.append((top, left, left + 90, top + height // 2))
    if candidates:
        # The closed dropdown button is above process rows / any open popup.
        _, _, x, y = min(candidates, key=lambda item: (item[0], item[1]))
        return (x, y)

    # Fallback: centered 620px window on a 1280x800 screen.
    window_left = (screen_width - 620) // 2
    return (window_left + 520, 430)


def locate_sort_option(
    image: Path,
    target: str,
    screen_width: int = 1280,
    screen_height: int = 800,
    avoid_point: tuple[int, int] | None = None,
) -> tuple[int, int] | None:
    """Locate a visible sort option row in an open DropDown popup."""
    target_lower = " ".join(target.lower().split())
    is_desc = "high to low" in target_lower
    is_asc = "low to high" in target_lower
    is_memory = "memory" in target_lower
    is_pid = "pid" in target_lower

    matches: list[tuple[int, int, int, int]] = []
    for left, top, width, height, text in find_line_boxes(image):
        normalized = " ".join(text.lower().split())
        if is_memory and "memory" not in normalized:
            continue
        if is_pid and "pid" not in normalized:
            continue
        if is_desc and "high to low" not in normalized:
            continue
        if is_asc and "low to high" not in normalized:
            continue
        if left < screen_width // 4 or top < 120 or top > screen_height - 40:
            continue
        matches.append((top, left, left + min(width // 2, 180), top + height // 2))
    if not matches:
        return None
    if avoid_point is not None and len(matches) > 1:
        ax, ay = avoid_point
        # Prefer the match furthest from the dropdown button: that's the popup row.
        _, _, x, y = max(
            matches,
            key=lambda item: (abs(item[3] - ay) + abs(item[2] - ax) / 10),
        )
        return (x, y)
    # When only one match exists it's the popup row (the button shows the
    # current selection, which differs from the target in normal use).
    _, _, x, y = max(matches, key=lambda item: (item[0], item[1]))
    return (x, y)


def visible_sort_option_count(text: str) -> int:
    normalized = " ".join(text.lower().split())
    count = 0
    for label in SORT_LABELS:
        if label.lower() in normalized:
            count += 1
            continue
        tokens = label.lower().replace("(", " ").replace(")", " ").split()
        if all(token in normalized for token in tokens):
            count += 1
    return count


def choose_sort(
    monitor: QemuMonitor,
    pointer: QemuInput,
    index: int,
    screenshots: Path,
) -> None:
    """Select a GTK DropDown option and leave focus on SearchEntry."""
    if not 0 <= index < len(SORT_LABELS):
        raise ValueError(f"invalid sort option index: {index}")
    target = SORT_LABELS[index]

    # Use a pointer click to open the DropDown. This is a real UI interaction
    # and avoids flaky keyboard focus traversal on a loaded TCG VM.
    locate_shot = screenshots / f"sort-locate-{index}.ppm"
    monitor.screenshot(locate_shot)
    screen_w, screen_h = ppm_size(locate_shot)
    dropdown_x, dropdown_y = locate_dropdown_button(locate_shot, screen_w, screen_h)

    opened_ocr = ""
    opened = False
    for attempt in range(3):
        pointer.click(dropdown_x, dropdown_y, screen_w, screen_h)
        deadline = time.monotonic() + 4.0
        while time.monotonic() < deadline:
            image = screenshots / f"sort-popover-{index}-keyboard-open.ppm"
            monitor.screenshot(image)
            opened_ocr = subprocess.run(
                ["tesseract", str(image), "stdout", "--psm", "6"],
                check=True,
                capture_output=True,
                text=True,
            ).stdout
            visible = visible_sort_option_count(opened_ocr)
            target_visible = target.lower() in " ".join(opened_ocr.lower().split())
            if visible >= 4 or (target_visible and visible >= 3):
                opened = True
                break
            time.sleep(0.3)
        if opened:
            break
        # Missed click or transient popup dismissal: nudge around the row and retry.
        dropdown_y += 18 if attempt == 0 else -36

    if not opened:
        raise RuntimeError(
            f"sort popup did not show the expected options before selecting {target!r}; "
            f"OCR={opened_ocr.strip()!r}"
        )

    # Give the popup a moment to settle before selection.
    time.sleep(0.3)

    # Select the requested option. Click the option row at the dropdown's
    # horizontal position (the popup aligns with the dropdown button).
    option_point = locate_sort_option(
        screenshots / f"sort-popover-{index}-keyboard-open.ppm",
        target,
        screen_w,
        screen_h,
        avoid_point=(dropdown_x, dropdown_y),
    )
    if option_point is not None:
        pointer.click(dropdown_x, option_point[1], screen_w, screen_h)
    else:
        # Fall back to keyboard navigation inside the open popup.
        if index == 0:
            monitor.key("down")
            time.sleep(0.1)
            monitor.key("up")
            time.sleep(0.1)
        else:
            for _ in range(index):
                monitor.key("down")
                time.sleep(0.1)
        monitor.key("ret")
    time.sleep(0.4)

    # Restore focus to SearchEntry for the next interaction.
    pointer.click(max(dropdown_x - 260, 400), dropdown_y, screen_w, screen_h)
    time.sleep(0.2)
    print(
        f"SORT_SELECTION index={index} label={target!r} "
        f"dropdown=({dropdown_x},{dropdown_y}) option={option_point!r}",
        flush=True,
    )
def parse_int_list(value: str) -> list[int]:
    return [int(item) for item in value.split(",") if item]


def assert_monotonic(values: list[int], descending: bool, what: str) -> None:
    pairs = zip(values, values[1:])
    valid = all(a >= b for a, b in pairs) if descending else all(a <= b for a, b in pairs)
    if not valid:
        raise AssertionError(f"{what} order is incorrect: {values}")


def main() -> int:
    if len(sys.argv) != 5:
        print(
            f"Usage: {sys.argv[0]} QEMU-MONITOR-SOCKET QEMU-QMP-SOCKET SERIAL-LOG ARTIFACT-DIRECTORY",
            file=sys.stderr,
        )
        return 2
    socket_path, qmp_path, serial_path, artifact_dir = map(Path, sys.argv[1:])
    screenshots = artifact_dir / "monitor-screenshots"
    screenshots.mkdir(parents=True, exist_ok=True)
    log_path = artifact_dir / "VEYRA-MONITOR-interactive-test.txt"
    monitor = QemuMonitor(socket_path)
    pointer = QemuInput(qmp_path)
    current_count = len([
        line for line in serial_text(serial_path).splitlines()
        if line.startswith("VEYRA_MONITOR_UI_STATE ")
    ])
    test_status = "RUNNING"

    try:
        ready = wait_for_line(serial_path, r"VEYRA_MONITOR_UI_READY=PASS")
        print(f"PASS monitor process launched on live Wayland desktop: {ready}")
        # The guest marker is emitted as soon as the PID exists, before GTK is
        # guaranteed to have mapped a window. Wait for a real GTK snapshot/state.
        metric_line = wait_for_line(
            serial_path,
            r"VEYRA_MONITOR_METRICS .*cpu_pct=(?:[0-9]+(?:\\.[0-9]+)?|unavailable).*memory_used_kib=[0-9].*memory_total_kib=[0-9]",
            timeout=20,
        )
        metric_fields = dict(re.findall(r"([a-z_]+)=([^ ]*)", metric_line))
        if int(metric_fields.get("process_count", "0")) < 1:
            raise AssertionError(f"monitor process list did not populate: {metric_line}")
        state, current_count = wait_state(serial_path, "", "memory_desc", current_count)
        if int(state.get("shown", "0")) < 1:
            raise AssertionError(f"initial process rows did not populate: {state}")
        print(f"PASS CPU/RAM/procfs values displayed by GTK update path: {metric_line}")
        # A sampler snapshot can arrive before GTK/labwc has completed the
        # first frame. Do not screenshot or send input until the top-level
        # window has a real compositor allocation.
        state, current_count = wait_for_window_allocation(
            serial_path, current_count, timeout=15.0
        )
        initial_ocr = capture(monitor, screenshots, "monitor-00-initial")
        if "System Monitor" not in initial_ocr or "CPU" not in initial_ocr or "Memory" not in initial_ocr:
            raise AssertionError(f"initial Monitor screenshot missed required UI labels: {initial_ocr!r}")

        # Filter by a known session process name, then by PID 1. The PID query
        # is made while ascending PID order is selected so PID 1 must be visible.
        set_query(monitor, pointer, "labwc")
        state, current_count = wait_state(serial_path, "labwc", "memory_desc", current_count)
        if "labwc" not in state.get("names", "").split("|") or int(state["matches"]) < 1:
            raise AssertionError(f"name search failed: {state}")
        capture(monitor, screenshots, "monitor-01-name-search")
        print("PASS process-name search")

        set_query(monitor, pointer, "1")
        choose_sort(monitor, pointer, 2, screenshots)
        state, current_count = wait_state(serial_path, "1", "pid_asc", current_count)
        pids = parse_int_list(state.get("pids", ""))
        if not pids or pids[0] != 1:
            raise AssertionError(f"PID search did not include PID 1 first: {state}")
        capture(monitor, screenshots, "monitor-02-pid-search")
        print("PASS PID search (PID 1 present with ascending PID sort)")

        # Return to the search field, verify empty results, then clear and
        # confirm the process list returns to the full unfiltered snapshot.
        # choose_sort() restores SearchEntry focus after committing the option.
        set_query(monitor, pointer, "veyraxyznomatch")
        state, current_count = wait_state(serial_path, "veyraxyznomatch", "pid_asc", current_count)
        if int(state["matches"]) != 0 or state.get("shown") != "0":
            raise AssertionError(f"empty search result was not handled: {state}")
        # The serial state marker is emitted inside the GTK update callback,
        # just before GTK's compositor frame is painted. Poll actual screenshots
        # rather than assuming the first frame after the marker is already current.
        empty_ocr = wait_for_screen_text(
            monitor, screenshots, "monitor-03-empty-results", "No matching"
        )
        print("PASS empty results and visible empty-state label")

        set_query(monitor, pointer, "")
        state, current_count = wait_state(serial_path, "", "pid_asc", current_count)
        if int(state["matches"]) < 1 or int(state["shown"]) < 1:
            raise AssertionError(f"clearing search did not restore results: {state}")
        capture(monitor, screenshots, "monitor-04-cleared-search")
        print("PASS clearing search restores process rows")

        # SearchEntry currently has focus. Tab transfers focus to the sort
        # dropdown. Each selection is a real GTK keyboard interaction.
        for index, sort_name, descending, field in [
            (0, "memory_desc", True, "memory_kib"),
            (1, "memory_asc", False, "memory_kib"),
            (2, "pid_asc", False, "pids"),
            (3, "pid_desc", True, "pids"),
        ]:
            choose_sort(monitor, pointer, index, screenshots)
            state, current_count = wait_state(serial_path, "", sort_name, current_count)
            numbers = parse_int_list(state.get(field, ""))
            if len(numbers) < 2:
                raise AssertionError(f"sort needs at least two visible values to verify direction: {state}")
            assert_monotonic(numbers, descending, sort_name)
            capture(monitor, screenshots, f"monitor-05-{sort_name}")
            print(f"PASS {sort_name}: {numbers}")

        # Exercise labwc's interactive resize mode and require a GTK-reported
        # allocation change, rather than treating key delivery alone as proof.
        original_width = int(state.get("window_width", "0"))
        original_height = int(state.get("window_height", "0"))
        if original_width <= 0 or original_height <= 0:
            raise AssertionError(f"initial window allocation is unavailable: {state}")
        monitor.key("alt-f8")
        for _ in range(12):
            monitor.key("right")
            monitor.key("down")
        monitor.key("enter")
        state, current_count = wait_for_window_resize(
            serial_path, current_count, original_width, original_height
        )
        print(
            "PASS window resize verified: "
            f"{original_width}x{original_height} -> "
            f"{state['window_width']}x{state['window_height']}"
        )
        resized_ocr = capture(monitor, screenshots, "monitor-06-resized")
        if "CPU" not in resized_ocr or "Memory" not in resized_ocr:
            print("WARNING resize OCR missed a metric heading; image retained for review")
        monitor.key("alt-f10")
        time.sleep(1)
        maximize_ocr = capture(monitor, screenshots, "monitor-07-maximized")
        if "CPU" not in maximize_ocr or "Memory" not in maximize_ocr:
            print("WARNING maximize OCR missed a metric heading; image retained for review")
        monitor.key("alt-f10")
        time.sleep(1)
        capture(monitor, screenshots, "monitor-08-restored")
        print("PASS interactive resize mode and maximize/restore inputs completed; captures retained")

        wait_for_line(serial_path, r"VEYRA_MONITOR_RESOURCE_WINDOW_END", timeout=90)
        resource_lines = [
            line for line in serial_text(serial_path).splitlines()
            if line.startswith("VEYRA_MONITOR_RESOURCE ")
        ]
        if not resource_lines:
            raise RuntimeError("Monitor resource sampling summary missing")
        print(f"RESOURCE {resource_lines[-1]}")

        monitor.key("alt-f4")
        wait_for_line(serial_path, r"VEYRA_MONITOR_CLOSE_PASS", timeout=20)
        print("PASS Monitor closes cleanly")
        wait_for_line(serial_path, r"VEYRA_MONITOR_REOPEN_READY=PASS", timeout=30)
        state, current_count = wait_state(serial_path, "", "memory_desc", current_count, timeout=20)
        if int(state.get("shown", "0")) < 1:
            raise AssertionError(f"reopened Monitor did not repopulate processes: {state}")
        reopen_ocr = capture(monitor, screenshots, "monitor-09-reopened")
        if "System Monitor" not in reopen_ocr:
            print("WARNING reopened-window OCR missed the title; image retained for review")
        monitor.key("alt-f4")
        wait_for_line(serial_path, r"VEYRA_MONITOR_REOPEN_CLOSE_PASS", timeout=20)
        print("PASS Monitor reopens and closes a second time")

        # The guest reporter emits one main-thread duration per accepted
        # snapshot. Sampling is on a worker; this bounds GTK-side rendering.
        text = serial_text(serial_path)
        ui_times = [int(value) for value in re.findall(r"VEYRA_MONITOR_UI_UPDATE_MAX_MS=(\d+)", text)]
        sample_times = [int(value) for value in re.findall(r"sample_ms=(\d+)", text)]
        if len(ui_times) < 20 or max(ui_times) >= 100:
            raise AssertionError(
                "expected at least 20 GTK refresh updates below 100 ms; "
                f"observed {len(ui_times)} updates with max {max(ui_times) if ui_times else 'none'} ms"
            )
        if len(sample_times) < 20 or max(sample_times) >= 1500:
            raise AssertionError(
                "expected at least 20 background procfs refreshes below 1500 ms; "
                f"observed {len(sample_times)} samples with max "
                f"{max(sample_times) if sample_times else 'none'} ms"
            )
        print(f"PASS responsiveness: max GTK update={max(ui_times)} ms; max sampler={max(sample_times)} ms")
        test_status = "PASS"
        print("VEYRA_MONITOR_INTERACTIVE_RESULT=PASS")
    except Exception as error:  # keep full console diagnostics in the CI artifact
        test_status = f"FAIL: {error}"
        print(f"VEYRA_MONITOR_INTERACTIVE_RESULT={test_status}", file=sys.stderr)
        raise
    finally:
        pointer.close()
        monitor.close()
        serial_lines = serial_text(serial_path).splitlines()
        evidence = [
            f"Interactive Monitor QEMU result: {test_status}",
            f"Serial log: {serial_path}",
            f"Screenshot/OCR directory: {screenshots}",
            "Captured screenshots:",
        ]
        evidence.extend(f"  {path.name}" for path in sorted(screenshots.glob("monitor-*")))
        evidence.append("Relevant serial evidence:")
        evidence.extend(
            f"  {line}" for line in serial_lines
            if line.startswith(("VEYRA_MONITOR_", "VEYRA_GRAPHICAL_CHECK_post_monitor_"))
        )
        log_path.write_text("\n".join(evidence) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
