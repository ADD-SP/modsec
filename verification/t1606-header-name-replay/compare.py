#!/usr/bin/env python3
"""Compare the public direct and later TX observations for the paired runs."""

from pathlib import Path
import re

ROOT = Path(__file__).parent / "outcomes"
MODES = (
    "REQUEST_HEADERS-names-none",
    "REQUEST_HEADERS-names-lowercase",
    "RESPONSE_HEADERS-names-none",
    "RESPONSE_HEADERS-names-lowercase",
    "REQUEST_HEADERS-fruit-none",
    "REQUEST_HEADERS-fruit-lowercase",
    "RESPONSE_HEADERS-fruit-none",
    "RESPONSE_HEADERS-fruit-lowercase",
)
OBSERVED_PREFIXES = (
    "LOG 825333 ",
    "LOG 825533 ",
    "LOG 86101 ",
    "LOG 86102 ",
    "TX hits ",
    "TX trace ",
    "TX label ",
    "TX val ",
)


def observations(path: Path) -> dict[str, list[str]]:
    cases: dict[str, list[str]] = {}
    active = None
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("CASE "):
            active = line.removeprefix("CASE ")
            cases[active] = []
        elif active is not None and line.startswith(OBSERVED_PREFIXES):
            line = re.sub(
                r'^TX (hits|trace|label|val) Some\("(.*)"\)$',
                r"TX \1 \2",
                line,
            )
            cases[active].append(line)
    return cases


def main() -> int:
    for mode in MODES:
        native = observations(ROOT / f"{mode}.native.txt")
        rust = observations(ROOT / f"{mode}.rust-current.txt")
        expected = 8 if "-fruit-" in mode else 13
        if len(native) != expected or native.keys() != rust.keys():
            raise SystemExit(
                f"{mode}: expected same {expected} cases, got {len(native)} / {len(rust)}"
            )
        mismatches = [case for case in native if native[case] != rust[case]]
        if mismatches:
            raise SystemExit(f"{mode}: observable mismatch: {mismatches}")
        print(f"{mode}: PASS ({len(native)} direct-msg/data and later-TX cases)")
    native_control = observations(ROOT / "response-order-control.native.txt")
    current_control = observations(ROOT / "response-order-control.current.txt")
    old_control = observations(ROOT / "response-order-control.before.txt")
    replay_control = observations(ROOT / "response-order-control.replay-only.txt")
    expected_native = [
        'LOG 825333 MSG "RESPONSE_HEADERS_NAMES:A-Crate=A-Crate" DATA "RESPONSE_HEADERS_NAMES:A-Crate=A-Crate"',
        'LOG 825533 MSG "RESPONSE_HEADERS_NAMES:A-Crate=A-Crate" DATA "RESPONSE_HEADERS_NAMES:A-Crate=A-Crate"',
    ]
    expected_old = [
        'LOG 825333 MSG "RESPONSE_HEADERS_NAMES:z-Pantry=z-Pantry" DATA "RESPONSE_HEADERS_NAMES:z-Pantry=z-Pantry"',
        'LOG 825533 MSG "RESPONSE_HEADERS_NAMES:z-Pantry=z-Pantry" DATA "RESPONSE_HEADERS_NAMES:z-Pantry=z-Pantry"',
    ]
    case = "p824-positive"
    native_rows = [line for line in native_control.get(case, []) if line.startswith(("LOG 825333 ", "LOG 825533 "))]
    current_rows = [line for line in current_control.get(case, []) if line.startswith(("LOG 825333 ", "LOG 825533 "))]
    old_rows = [line for line in old_control.get(case, []) if line.startswith(("LOG 825333 ", "LOG 825533 "))]
    replay_rows = [line for line in replay_control.get(case, []) if line.startswith(("LOG 825333 ", "LOG 825533 "))]
    if native_rows != expected_native or current_rows != expected_native:
        raise SystemExit("#824 native/current direct response NAMES controls do not match A-Crate")
    if old_rows != expected_old or replay_rows != expected_old:
        raise SystemExit("#824 before/replay-only response NAMES controls lost the prior z-Pantry result")
    print("#824 response IDs 825333/825533: PASS (native/current A-Crate; before/replay-only z-Pantry)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
