#!/usr/bin/env python3
"""Bounded local synthetic native UNIT producer smoke; never scans fixture trees."""
import argparse
import hashlib
import importlib.util
import json
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
spec = importlib.util.spec_from_file_location("unit_reference", HERE / "run_reference.py")
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=pathlib.Path, required=True)
    parser.add_argument("--fixture-root", type=pathlib.Path)
    args = parser.parse_args()
    # Two different paths deliberately share a basename and ordinal. This is
    # a synthetic discovery fixture, not an upstream test corpus.
    cases = [{"type": "op", "name": "contains", "param": "pear", "input": "ripe pear", "ret": 1},
             {"type": "op", "name": "contains", "param": "pear", "input": "ripe apple", "ret": 0}]
    outputs = []
    with tempfile.TemporaryDirectory(prefix="unit-producer-smoke-") as tmp:
        root = args.fixture_root.resolve() if args.fixture_root else pathlib.Path(tmp)
        for sub in ("operators/left", "operators/right"):
            path = root / sub / "fruit.json"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes((json.dumps(cases, separators=(",", ":")) + "\n").encode())
        # Use the established discovery implementation and serialized ledger.
        extract_spec = importlib.util.spec_from_file_location("extract", HERE / "extract.py")
        extract = importlib.util.module_from_spec(extract_spec)
        extract_spec.loader.exec_module(extract)
        _, _, discovery = extract.extract(root, "synthetic-unit-smoke-v1")
        groups = []
        for file in discovery["files"]:
            if file.get("status") == "discovered" and file.get("category") == "operators":
                source = file["path"]
                raw = (root / source).read_bytes()
                groups.append((source, json.loads(raw), "operators", hashlib.sha256(raw).hexdigest(),
                               list(range(len(json.loads(raw)))), raw))
        reference.build_runner()
        def invoke(lines):
            return subprocess.run([str(reference.BINARY)], input="".join(lines).encode("ascii"),
                                  capture_output=True, check=True, cwd=reference.SOURCE / "test").stdout
        for source, records, category, digest, positions, raw in groups:
            rows = reference.replay_cases([(source, records, category, digest, positions, raw)], invoke)
            outputs.extend(rows)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("w", encoding="utf-8", newline="\n") as stream:
        for row in outputs:
            stream.write(json.dumps(row, ensure_ascii=True, sort_keys=True) + "\n")
    if len(outputs) != 4 or any(row["status"] != "pass" for row in outputs):
        raise SystemExit("synthetic native producer KAT failed")
    print(f"native synthetic rows: {len(outputs)}; all fixture assertions passed")


if __name__ == "__main__":
    main()
