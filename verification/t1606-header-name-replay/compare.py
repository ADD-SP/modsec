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
)
OBSERVED_PREFIXES = (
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
        if len(native) != 13 or native.keys() != rust.keys():
            raise SystemExit(f"{mode}: expected same 13 cases, got {len(native)} / {len(rust)}")
        mismatches = [case for case in native if native[case] != rust[case]]
        if mismatches:
            raise SystemExit(f"{mode}: observable mismatch: {mismatches}")
        print(f"{mode}: PASS ({len(native)} direct-msg/data and later-TX cases)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
