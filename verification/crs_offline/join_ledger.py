#!/usr/bin/env python3
"""Join offline inventory entries to already-recorded stage invocation reports.

This is a reporting-only operation: it never launches a runner or evaluates a
fixture predicate. Duplicate source identities remain duplicate rows.
"""
from __future__ import annotations

import argparse
import json
from collections import defaultdict
from pathlib import Path
from typing import Any


def identity(value: object) -> tuple[object, ...] | None:
    if not isinstance(value, dict):
        return None
    path, ordinal, digest = value.get("path"), value.get("ordinal"), value.get("sha256")
    if not isinstance(path, str) or isinstance(ordinal, bool) or not isinstance(ordinal, int) or not isinstance(digest, str):
        return None
    return path, ordinal, digest


def stage_identity(value: object) -> tuple[object, ...] | None:
    base = identity(value)
    stage = value.get("stage_ordinal") if isinstance(value, dict) else None
    if base is None or isinstance(stage, bool) or not isinstance(stage, int):
        return None
    return (*base, stage)


def join_inventory(inventory: dict[str, Any], reports: list[Any]) -> dict[str, Any]:
    """Preserve every inventory/report row and annotate exact identity matches."""
    by_id: dict[tuple[object, ...], list[dict[str, Any]]] = defaultdict(list)
    malformed_reports = []
    for index, report in enumerate(reports):
        key = identity(report.get("identity")) if isinstance(report, dict) else None
        if key is None:
            malformed_reports.append({"index": index, "report": report})
        else:
            by_id[key].append(report)

    rows: list[dict[str, Any]] = []
    seen: dict[tuple[object, ...], int] = defaultdict(int)
    inventory_counts: dict[tuple[object, ...], int] = defaultdict(int)
    for file in inventory.get("files", []):
        for test in file.get("tests", []):
            key = identity(test.get("identity"))
            if key is not None:
                inventory_counts[key] += 1
    for file in inventory.get("files", []):
        file_path, digest = file.get("path"), file.get("sha256")
        for test in file.get("tests", []):
            ident = test.get("identity", {})
            key = identity(ident)
            seen[key] += 1
            matches = by_id.get(key, []) if key is not None else []
            if key is not None:
                by_id[key]  # retain source duplicate cardinality; no deduplication
            stage_rows = []
            for stage in test.get("stages", []):
                if not isinstance(stage, dict):
                    stage_rows.append({"identity": None, "inventory": stage, "reports": [],
                                       "assertion_status": "unevaluated"})
                    continue
                stage_id = stage.get("identity", {})
                stage_key = (file_path, test.get("ordinal"), digest, stage.get("ordinal"))
                stage_matches = [r for r in matches if any(
                    isinstance(s, dict) and stage_identity(s.get("identity")) == stage_key
                    for s in (r.get("invocation_ledger", [])
                              if isinstance(r.get("invocation_ledger", []), list) else [])
                )]
                stage_rows.append({"identity": stage_id, "inventory": stage,
                                   "reports": stage_matches,
                                   "assertion_status": next((p.get("assertion_status") for r in stage_matches
                                                              for p in (r.get("prepared_stages", []) if isinstance(r.get("prepared_stages", []), list) else [])
                                                              if isinstance(p, dict)
                                                              if stage_identity(p.get("identity")) == stage_key), "unevaluated")})
            statuses = [r.get("stage_output_assessment", {}) for r in matches
                        if isinstance(r.get("stage_output_assessment", {}), dict)]
            reports_failed = [r for r in matches if r.get("transport_error") or r.get("timed_out") or
                              r.get("read_error") or r.get("parse_error")]
            rows.append({"identity": ident, "inventory": test, "report_count": len(matches),
                         "duplicate_inventory_identity": inventory_counts[key] > 1 if key is not None else False,
                         "duplicate_reports": len(matches) > 1,
                         "transport_reliability": "failure" if reports_failed else ("recorded" if matches else "missing"),
                         "completeness": [a.get("complete", False) for a in statuses],
                         "reports": matches, "stages": stage_rows})
    extras = [r for key, group in by_id.items() for r in group
              if not any(identity(row.get("identity")) == key for row in rows)]
    file_rows = []
    for file in inventory.get("files", []):
        file_key = (file.get("path"), file.get("sha256"))
        file_matches = [report for report in reports
                        if isinstance(report, dict)
                        and isinstance(report.get("identity"), dict)
                        and (report["identity"].get("path"), report["identity"].get("sha256")) == file_key]
        file_rows.append({"path": file.get("path"), "sha256": file.get("sha256"),
                          "inventory_status": file.get("status"), "inventory": file,
                          "report_count": len(file_matches), "reports": file_matches})
    return {"mode": "reporting_only", "predicate_evaluation": "not_performed",
            "inventory_file_count": len(inventory.get("files", [])), "files": file_rows,
            "test_rows": rows,
            "extra_reports": extras, "malformed_report_indexes": malformed_reports,
            "report_identity_counts": {json.dumps(list(k), ensure_ascii=False): len(v) for k, v in by_id.items()}}


def load_json(path: str) -> Any:
    with Path(path).open(encoding="utf-8") as stream:
        return json.load(stream)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inventory", required=True, help="existing inventory JSON")
    parser.add_argument("--reports", required=True, help="JSON array of recorded invocation reports")
    args = parser.parse_args()
    try:
        result = join_inventory(load_json(args.inventory), load_json(args.reports))
    except (OSError, json.JSONDecodeError, TypeError, ValueError) as error:
        parser.error(str(error))
    print(json.dumps(result, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
