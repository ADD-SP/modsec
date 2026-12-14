#!/usr/bin/env python3
"""Fail closed if the checked-in official grammar inventory loses coverage."""
import json
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GRAMMAR = Path("/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy")
SCANNER = Path("/opt/modsecurity-3.0.17/src/parser/seclang-scanner.ll")

def main():
    inventory = json.loads((ROOT / "grammar-inventory.json").read_text())
    assert inventory["production_count"] == 15
    assert inventory["alternative_count"] == 459
    assert len(inventory["classified_productions"]) == 15
    assert set(inventory["productions"]) == set(inventory["classified_productions"])
    assert all(p["alternatives"] == len(p["source_alternatives"])
               for p in inventory["productions"].values())
    if GRAMMAR.exists() and SCANNER.exists():
        with tempfile.NamedTemporaryFile() as output:
            with tempfile.NamedTemporaryFile() as rust:
                subprocess.run(["python3", str(ROOT / "tools/grammar_inventory.py"),
                                str(GRAMMAR), "--scanner", str(SCANNER), "--rust-output", rust.name,
                                "--output", output.name], check=True)
                assert Path(rust.name).read_text() == (ROOT / "src/generated_inventory.rs").read_text(), \
                    "checked-in Rust alternative catalog differs from pinned source"
            subprocess.run(["python3", str(ROOT / "tools/grammar_inventory.py"),
                            str(GRAMMAR), "--scanner", str(SCANNER), "--output", output.name], check=True)
            fresh = json.loads(Path(output.name).read_text())
        assert fresh == inventory, "checked-in inventory differs from pinned source extraction"
    assert inventory["scanner_definition_count"] == len(inventory["scanner_definitions"])
    assert inventory["scanner_definition_count"] > 300
    print(f"inventory: 15/15 productions, 459 alternatives, "
          f"{inventory['scanner_definition_count']} scanner definitions accounted")

if __name__ == "__main__":
    main()
