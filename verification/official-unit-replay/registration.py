#!/usr/bin/env python3
"""Enumerate native unit JSON registrations without interpreting test payloads."""
import argparse
import hashlib
import json
from pathlib import Path


def inventory(root: Path):
    cases = root / "test/test-cases"
    unit = root / "test/unit/unit.cc"
    loader = root / "test/common/modsecurity_test.cc"
    source = unit.read_text()
    # This is the official executable's registration logic: default operators
    # directory, with transformations appended iff target is the default.
    assert 'default_test_path = "test-cases/secrules-language-tests/operators"' in source
    assert 'test.load_tests();' in source
    assert 'if (test.target == default_test_path)' in source
    assert 'test.load_tests("test-cases/secrules-language-tests/transformations")' in source
    loader_text = loader.read_text()
    assert 'load_tests(this->target)' in loader_text
    assert 'load_test_json(path + "/" + filename)' in loader_text
    registered = []
    for rel in ("secrules-language-tests/operators", "secrules-language-tests/transformations"):
        for path in sorted((cases / rel).glob("*.json")):
            data = json.loads(path.read_text())
            if not isinstance(data, list):
                raise ValueError(f"official loader input is not array: {path}")
            registered.append((path, len(data)))
    all_json = sorted(cases.rglob("*.json"))
    registered_set = {p.resolve() for p, _ in registered}
    return registered, [(p, len(json.loads(p.read_text()))) for p in all_json if p.resolve() not in registered_set]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("source", type=Path)
    ap.add_argument("--output", type=Path, required=True)
    args = ap.parse_args()
    reg, extra = inventory(args.source)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("w") as out:
        out.write("kind\tpath\tentries\tsha256\n")
        for kind, rows in (("registered", reg), ("unregistered", extra)):
            for path, count in rows:
                out.write(f"{kind}\t{path.relative_to(args.source / 'test/test-cases')}\t{count}\t{hashlib.sha256(path.read_bytes()).hexdigest()}\n")
    print(f"registered_files={len(reg)} registered_entries={sum(n for _, n in reg)} "
          f"unregistered_files={len(extra)} unregistered_entries={sum(n for _, n in extra)}")


if __name__ == "__main__":
    main()
