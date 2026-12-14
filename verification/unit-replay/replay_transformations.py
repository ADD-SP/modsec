#!/usr/bin/env python3
"""Replay unchanged transformation inventory through the public byte API."""
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INVENTORY = ROOT / "verification/unit-inventory/cases.jsonl"
SUPPORTED = {"lowercase", "trim", "removeWhitespace", "removeNulls", "urlDecode", "urlDecodeUni", "hexEncode", "sha1", "htmlEntityDecode", "jsDecode"}

def main():
    entries = [json.loads(line) for line in INVENTORY.read_text(encoding="utf-8").split("\n") if line]
    entries = [row for row in entries if row["category"] == "transformations"]
    output = []
    for row in entries:
        case = row["case"]
        name, value = case.get("name"), case.get("input")
        observation = error = None
        if name not in SUPPORTED:
            error = "unsupported_transformation"
        elif not isinstance(value, str):
            error = "invalid_fixture_input"
        else:
            request = f"transform-{name}\t{value.encode('utf-8').hex()}\n".encode()
            proc = subprocess.run(["cargo", "run", "--locked", "--quiet", "-p", "modsec-unit-replay"], cwd=ROOT, input=request, capture_output=True)
            raw = proc.stdout
            if proc.returncode or not raw.endswith(b"\n") or raw.count(b"\n") != 1:
                error = "adapter_process_or_framing_error"
            else:
                try:
                    observation = bytes.fromhex(raw[:-1].decode("ascii"))
                except (ValueError, UnicodeDecodeError):
                    error = "adapter_output_error"
        expected = case.get("output")
        expected_bytes = expected.encode("utf-8") if isinstance(expected, str) else None
        verdict = "not_asserted" if observation is None or expected_bytes is None else ("pass" if observation == expected_bytes else "fail")
        output.append({"id": f"transformations:{row['source']}#{row['ordinal']}", "source": row["source"], "ordinal": row["ordinal"], "case": case, "expected_output_hex": expected_bytes.hex() if expected_bytes is not None else None, "actual_output_hex": observation.hex() if observation is not None else None, "assertion": verdict, "adapter_error": error})
    path = ROOT / "verification/unit-replay/results/transformations.jsonl"
    path.write_text("".join(json.dumps(x, ensure_ascii=True) + "\n" for x in output), encoding="utf-8")
    from collections import Counter
    print(json.dumps({"total": len(output), **Counter(x["assertion"] for x in output), "unsupported": sum(x["adapter_error"] == "unsupported_transformation" for x in output), "result": str(path)}, sort_keys=True))

if __name__ == "__main__":
    main()
