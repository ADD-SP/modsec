#!/usr/bin/env python3
"""Bounded comparison of the public clients' marker messages; raw host results remain separate."""
import re
import sys
from pathlib import Path

def messages(text):
    result = {}
    case = None
    for line in text.splitlines():
        if line.startswith("CASE "):
            case = line.split()[1]
            if case in result:
                raise ValueError("duplicate case")
            result[case] = []
        elif line.startswith("MESSAGE "):
            match = re.fullmatch(r'MESSAGE id=(\d+)(?: phase=\d+ msg="[^"]*")? data="([^"]*)"', line)
            if not match or case is None:
                raise ValueError(line)
            result[case].append((int(match[1]), match[2]))
    return result

def check(native, rust):
    cases = ["json-empty", "json-exact", "json-extra", "plain", "form-exact", "form-extra", "json-fresh"]
    assert list(native) == list(rust) == cases
    for name in cases:
        expected = []
        for phase in range(1, 6):
            base = 275700 + phase * 100
            value = "" if phase == 1 or name.startswith("form-") else "1" if name == "json-extra" else "0"
            expected.append((base + 3, ";".join(f"{key}=[{value}]" for key in ["direct", "single", "independent", "repeated"])))
            pattern = {"": 0, "0": 1, "1": 2}[value]
            expected.extend((base + 10 + pattern * 4 + variable, "") for variable in range(4))
        assert native[name] == expected, ("native known-answer", name, native[name])
        assert rust[name] == native[name], ("paired difference", name, rust[name], native[name])
    return 7 * 5

if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        assert messages('CASE apple\nMESSAGE id=1 phase=2 msg="m" data="x"') == messages('CASE apple\nMESSAGE id=1 data="x"')
        try:
            messages('CASE apple\nMESSAGE invalid')
        except ValueError:
            pass
        else:
            raise AssertionError("bad record accepted")
        try:
            check({}, {})
        except AssertionError:
            pass
        else:
            raise AssertionError("missing cases accepted")
        print("self-tests passed")
    else:
        print("compared case-phases:", check(*(messages(Path(p).read_text()) for p in sys.argv[1:])))
