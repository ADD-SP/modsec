#!/usr/bin/env python3
"""Replay untouched Automake transformation fixtures through the Rust bridge.

The upstream files are read-only inputs. This records each source occurrence
separately; unsupported public transformations remain explicit non-executions.
"""
import hashlib
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "verification/unit-replay"))
import replay_transformations as replay

SOURCE = Path("/opt/modsecurity-3.0.17/test/test-cases/unit")
FIXTURES = (
    "transformation-hash-base64.json",
    "transformation-html-entity-decode.json",
)


def main():
    output = []
    for filename in FIXTURES:
        path = SOURCE / filename
        raw = path.read_bytes()
        cases = json.loads(raw)
        for ordinal, case in enumerate(cases):
            row = {"source": f"unit/{filename}", "ordinal": ordinal, "case": case}
            item = replay.replay_entry(row, replay.run_adapter, trusted_source_bytes=raw)
            item["source_sha256"] = hashlib.sha256(raw).hexdigest()
            item["official_assertions"] = {
                "ret_expected": case.get("ret"),
                "ret_actual": "not exposed by transformation public API",
                "ret_assertion": "not_representable",
                "output_expected": item["expected_output_hex"],
                "output_actual": item["actual_output_hex"],
                "output_assertion": item["assertion"],
            }
            output.append(item)
    result = ROOT / "verification/official-unit-replay/automake-transformations.jsonl"
    replay.write_results(output, result)
    from collections import Counter
    print(json.dumps({"occurrences": len(output), **Counter(x["assertion"] for x in output),
                      "executed": sum(x["execution_state"] == "observed" for x in output),
                      "result": str(result)}, sort_keys=True))


if __name__ == "__main__":
    main()
