"""Run the bounded fruit discovery batch through real component producers."""
import hashlib
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fruit_batch_ledger
import paired_report
import run_reference


def _native_rows(discovery, bindings):
    """Invoke the native reference component on exact discovered cases."""
    groups = []
    for item in bindings:
        source_case = next(row["case"] for file_record in discovery["files"]
                           if file_record.get("path") == item["identity"]["path"]
                           for row in file_record.get("cases", [])
                           if row.get("ordinal") == item["identity"]["ordinal"])
        groups.append((item["identity"]["path"], [source_case],
                       item["identity"]["category"], item["source_sha256"]))
    run_reference.build_runner()

    def invoke(lines):
        return subprocess.run([str(run_reference.BINARY)], input="".join(lines).encode("ascii"),
                              capture_output=True, check=True,
                              cwd=run_reference.SOURCE / "test").stdout

    observed = run_reference.replay_cases(groups, invoke)
    rows = []
    for item, raw in zip(bindings, observed, strict=True):
        ident = item["identity"]
        case = raw["case"]
        common = {"id": f"{ident['category']}:{ident['path']}#{ident['ordinal']}",
                  "category": ident["category"], "source": ident["path"],
                  "ordinal": ident["ordinal"], "source_sha256": item["source_sha256"],
                  "adapter_error": raw.get("error"), "raw_observation": raw.get("raw_observation"),
                  "assertion": raw.get("judgment")}
        if ident["category"] == "operators":
            input_bytes = bytes.fromhex(raw["effective_input_hex"])
            verdict = raw.get("raw_observation", "").split("\t", 1)[0]
            rows.append({**common, "expected_raw": case.get("ret"),
                         "expected": bool(case["ret"]), "observation": verdict == "MATCH",
                         "effective_input_hex": input_bytes.hex(),
                         "effective_input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                         "effective_param_hex": raw["effective_param_hex"],
                         "conversion_evidence": "unit_test_upstream_input_v1+utf8_param_v1"})
        else:
            input_bytes = bytes.fromhex(raw["effective_input_hex"])
            actual = raw.get("actual")
            expected = case.get("output")
            expected_bytes = run_reference.upstream_json2bin(expected).encode("utf-8", "surrogateescape")
            rows.append({**common, "input_hex": input_bytes.hex(),
                         "input_sha256": hashlib.sha256(input_bytes).hexdigest(),
                         "conversion_evidence": "upstream_json2bin_v1",
                         "expected_output_hex": expected_bytes.hex(), "expected_output_raw": expected,
                         "expected_output_state": "assertable", "actual_output_hex": actual,
                         "actual_equals_expected": (bytes.fromhex(actual) == expected_bytes
                                                     if actual is not None else None)})
    return rows


def measure():
    batch = fruit_batch_ledger.discover()
    try:
        native = {"side": "native", "producer": paired_report.PRODUCERS["native"],
                  "source_sha256": "per-row", "rows": _native_rows(batch["discovery"], batch["bindings"])}
        # Rust replay is intentionally explicit unavailable; its current CLI is
        # tied to the unrelated checked-in inventory rather than these sources.
        rust = {"side": "rust", "producer": paired_report.PRODUCERS["rust"],
                "source_sha256": None, "rows": None}
        return {"discovery": batch["discovery"], "native": native, "rust": rust,
                "report": paired_report.report(batch["discovery"], native, rust),
                "_temporary_directory": batch["_temporary_directory"]}
    except BaseException:
        batch["_temporary_directory"].cleanup()
        raise


if __name__ == "__main__":
    result = measure()
    result.pop("_temporary_directory", None)
    print(json.dumps(result, indent=2, sort_keys=True))
