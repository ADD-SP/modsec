#!/usr/bin/env python3
"""Batch differential runner for isolated ModSecurity-compatible adapters.

Each adapter receives one JSON document on stdin and must emit a JSON document
with a ``results`` array. Every case is retained with raw adapter output.
"""
from __future__ import annotations

import argparse
import json
import os
import shlex
import subprocess
import sys
from pathlib import Path
from typing import Any


def normalize(value: Any) -> Any:
    """Normalize only volatile timestamps, addresses, and transaction IDs."""
    if isinstance(value, dict):
        out = {}
        for key, item in value.items():
            if key.lower() in {"timestamp", "time", "elapsed_ms", "duration_ms", "memory_address"}:
                out[key] = "<volatile>"
            elif key.lower() in {"transaction_id", "transactionid", "unique_id"}:
                out[key] = "<transaction-id>"
            else:
                out[key] = normalize(item)
        return out
    if isinstance(value, list):
        return [normalize(item) for item in value]
    return value


def invoke(command: str, payload: dict[str, Any], timeout: float) -> tuple[Any, str, str, int]:
    proc = subprocess.run(shlex.split(command), input=json.dumps(payload), text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout,
                          env={**os.environ, "ORACLE2_OFFLINE": "1"})
    try:
        output = json.loads(proc.stdout)
    except json.JSONDecodeError:
        output = {"_invalid_json": True, "stdout": proc.stdout}
    return output, proc.stdout, proc.stderr, proc.returncode


def compare(cases: list[dict[str, Any]], reference: str, candidate: str, timeout: float) -> dict[str, Any]:
    payload = {"protocol": "oracle2-batch-v1", "cases": cases}
    ref, ref_raw, ref_err, ref_rc = invoke(reference, payload, timeout)
    cand, cand_raw, cand_err, cand_rc = invoke(candidate, payload, timeout)
    ref_results = ref.get("results") if isinstance(ref, dict) else None
    cand_results = cand.get("results") if isinstance(cand, dict) else None
    mismatches = []
    if not isinstance(ref_results, list) or not isinstance(cand_results, list):
        mismatches.append({"kind": "protocol", "reference_results": isinstance(ref_results, list), "candidate_results": isinstance(cand_results, list)})
    else:
        for i in range(max(len(cases), len(ref_results), len(cand_results))):
            rr = ref_results[i] if i < len(ref_results) else {"_missing": True}
            cr = cand_results[i] if i < len(cand_results) else {"_missing": True}
            if normalize(rr) != normalize(cr):
                mismatches.append({"index": i, "case": cases[i] if i < len(cases) else None,
                                   "reference": rr, "candidate": cr,
                                   "reference_normalized": normalize(rr), "candidate_normalized": normalize(cr)})
    return {"protocol": "oracle2-report-v1", "case_count": len(cases), "mismatch_count": len(mismatches),
            "mismatches": mismatches, "raw": {"reference": {"returncode": ref_rc, "stdout": ref_raw, "stderr": ref_err},
                                               "candidate": {"returncode": cand_rc, "stdout": cand_raw, "stderr": cand_err}},
            "normalization": "JSON fields timestamp/time/elapsed_ms/duration_ms/memory_address replaced; transaction_id/transactionid/unique_id values mapped to one placeholder. Raw output retained."}


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("cases", type=Path, help="generator JSON file")
    p.add_argument("--reference", required=True, help="local reference adapter command")
    p.add_argument("--candidate", required=True, help="local candidate adapter command")
    p.add_argument("--timeout", type=float, default=120)
    p.add_argument("--output", type=Path, required=True)
    a = p.parse_args()
    bundle = json.loads(a.cases.read_text(encoding="utf-8"))
    report = compare(bundle["cases"], a.reference, a.candidate, a.timeout)
    report["generator"] = {k: bundle.get(k) for k in ("generator", "seed", "requested", "unique")}
    a.output.parent.mkdir(parents=True, exist_ok=True)
    a.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"cases": report["case_count"], "mismatches": report["mismatch_count"], "report": str(a.output)}))
    return 1 if report["mismatch_count"] else 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        print(f"oracle2: {exc}", file=sys.stderr)
        raise SystemExit(2)
