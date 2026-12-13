#!/usr/bin/env python3
"""Fail closed if the checked-in official grammar inventory loses coverage."""
import json
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GRAMMAR = Path("/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy")

def main():
    inventory = json.loads((ROOT / "grammar-inventory.json").read_text())
    assert inventory["production_count"] == 15
    assert inventory["alternative_count"] == 459
    assert len(inventory["classified_productions"]) == 15
    assert set(inventory["productions"]) == set(inventory["classified_productions"])
    assert all(p["alternatives"] == len(p["source_alternatives"])
               for p in inventory["productions"].values())
    if GRAMMAR.exists():
        with tempfile.NamedTemporaryFile() as output:
            with tempfile.NamedTemporaryFile() as rust:
                subprocess.run(["python3", str(ROOT / "tools/grammar_inventory.py"),
                                str(GRAMMAR), "--rust-output", rust.name,
                                "--output", output.name], check=True)
                assert Path(rust.name).read_text() == (ROOT / "src/generated_inventory.rs").read_text(), \
                    "checked-in Rust alternative catalog differs from pinned source"
            subprocess.run(["python3", str(ROOT / "tools/grammar_inventory.py"),
                            str(GRAMMAR), "--output", output.name], check=True)
            fresh = json.loads(Path(output.name).read_text())
        assert fresh == inventory, "checked-in inventory differs from pinned source extraction"
    print("inventory: 15/15 productions classified; 459 source alternatives accounted")

if __name__ == "__main__":
    main()
