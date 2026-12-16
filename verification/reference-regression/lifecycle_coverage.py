"""Passive, versioned lifecycle coverage view for retained producer rows.

This module joins declared calls and measured calls by source identity and stage
name. It never decides a paired comparison or repairs malformed evidence.
"""
from __future__ import annotations

from collections import defaultdict
from typing import Any

SCHEMA = "lifecycle-coverage-v1"
RUST_RUNNER_STAGES = ("request_headers", "request_body", "response_headers",
                      "response_body", "logging")


def adapt_declaration_envelope(inventory: dict[str, Any], native_records: list[Any],
                               rust_records: list[Any]) -> dict[str, Any]:
    """Passively reconcile adapt.py file receipts with producer rows.

    adapt.py records original array ordinals as one-based; batch producers use
    zero-based positions. We retain both explicitly and only join on immutable
    path+digest plus that conversion. This does not infer a stage schedule.
    """
    by_source: dict[tuple[Any, Any], list[dict[str, Any]]] = defaultdict(list)
    for side, records, path_key, digest_key in (
            ("native", native_records, "relative_path", "source_sha256"),
            ("rust", rust_records, "path", "source_file_sha256")):
        for row in records:
            if isinstance(row, dict):
                by_source[(row.get(path_key), row.get(digest_key))].append(
                    {"side": side, "row": row})
    positions = []
    problems = []
    declared_sources: set[tuple[Any, Any]] = set()
    for file_index, file in enumerate(inventory.get("files", [])):
        if not isinstance(file, dict):
            problems.append({"status": "malformed_declaration_file", "file_position": file_index})
            continue
        path, digest, count = file.get("source"), file.get("sha256"), file.get("original")
        if not isinstance(path, str) or not isinstance(digest, str) or len(digest) != 64:
            problems.append({"status": "source_identity_unavailable", "file": file})
            continue
        declared_sources.add((path, digest))
        failures = {entry.get("ordinal") for entry in file.get("case_failures", [])
                    if isinstance(entry, dict) and type(entry.get("ordinal")) is int}
        candidates = by_source.get((path, digest), [])
        if type(count) is not int or count < 0:
            positions.append({"path": path, "sha256": digest, "status": "positions_unavailable",
                              "file_status": file.get("status"), "native": [], "rust": []})
            continue
        for original_ordinal in range(1, count + 1):
            producer_position = original_ordinal - 1
            matched = {side: [item["row"] for item in candidates
                              if item["side"] == side and item["row"].get("ordinal") == producer_position]
                       for side in ("native", "rust")}
            status = "declared_invalid_case" if original_ordinal in failures else "declared_position"
            positions.append({"path": path, "sha256": digest,
                "original_ordinal_one_based": original_ordinal,
                "producer_position_zero_based": producer_position, "status": status,
                "native": {"status": "missing" if not matched["native"] else
                           "duplicate" if len(matched["native"]) > 1 else "observed",
                           "rows": matched["native"]},
                "rust": {"status": "missing" if not matched["rust"] else
                         "duplicate" if len(matched["rust"]) > 1 else "observed",
                         "rows": matched["rust"]}})
        expected = set(range(count))
        for item in candidates:
            row = item["row"]
            if type(row.get("ordinal")) is not int or row["ordinal"] not in expected:
                problems.append({"status": "orphan_or_inconsistent_position", "side": item["side"],
                                 "path": path, "sha256": digest, "row": row})
    # A lifecycle row can be perfectly well-formed yet refer to a source absent
    # from the declaration envelope. Do not silently lose it merely because no
    # per-file pass could discover it.
    for (path, digest), candidates in by_source.items():
        if (path, digest) not in declared_sources:
            for item in candidates:
                problems.append({"status": "orphan_source_not_in_declarations",
                                 "side": item["side"], "path": path,
                                 "sha256": digest, "row": item["row"]})
    return {"schema": "declaration-lifecycle-bridge-v1", "positions": positions,
            "position_count": len(positions), "problems": problems,
            "stage_schedule": "unavailable_without_explicit_stage_declaration",
            "verdict": None}


def adapt_rust_batch_records(records: list[dict[str, Any]]) -> dict[str, Any]:
    """Adapt retained `rust-batch-scope-v3` rows and their phase-call ledger.

    Producer schema is explicit: identity comes from path/source_file_sha256/
    ordinal, while each `observation.phase_calls` entry names its stage. The
    producer does not retain a separate schedule, so plan is intentionally
    empty rather than guessed from the case ordinal or phase list.
    """
    plans: list[dict[str, Any]] = []
    calls: list[dict[str, Any]] = []
    measurements: list[dict[str, Any]] = []
    loads: list[dict[str, Any]] = []
    for record in records:
        if not isinstance(record, dict):
            calls.append({"malformed_source_row": record})
            continue
        scope = record.get("producer_scope")
        if not isinstance(scope, dict):
            calls.append({"malformed_source_row": record, "reason": "missing_producer_scope"})
            continue
        if scope.get("schema") != "rust-batch-scope-v3":
            calls.append({"malformed_source_row": record, "reason": "unsupported_producer_schema"})
            continue
        path, digest, ordinal = record.get("path"), record.get("source_file_sha256"), record.get("ordinal")
        if (not isinstance(path, str) or not isinstance(digest, str) or len(digest) != 64
                or type(ordinal) is not int or ordinal < 0):
            calls.append({"malformed_source_row": record, "reason": "invalid_source_identity"})
            continue
        base = {"path": path, "sha256": digest, "ordinal": ordinal}
        for index, stage_name in enumerate(RUST_RUNNER_STAGES):
            plans.append({"identity": {**base, "stage_ordinal": index},
                          "stage_name": stage_name, "status": "scheduled",
                          "schedule_source": "run_rust_batch.py fixed ordered adapter contract"})
        actual = record.get("actual")
        loads.append({"status": "failure" if isinstance(actual, dict) and actual.get("kind") == "load_rejection"
                      else "success" if isinstance(actual, dict) and actual.get("kind") in
                      {"acceptance", "rejection", "stage_execution_error"}
                      else "unavailable", "source": base})
        # The producer's `observation` is the raw bridge string. Its parsed
        # public result array lives in `actual.stages`; do not parse or mistake
        # the raw string for structured evidence here.
        ledger = actual.get("stages") if isinstance(actual, dict) else None
        if isinstance(ledger, list):
            for index, entry in enumerate(ledger):
                if not isinstance(entry, dict) or not isinstance(entry.get("stage"), str):
                    calls.append({"malformed_source_row": entry, "reason": "malformed_stage",
                                  "source": base, "source_index": index})
                    continue
                ident = {**base, "stage_ordinal": index}
                calls.append({"identity": ident, "stage_name": entry["stage"],
                              "status": "called", "source_result": entry})
        error = actual
        if isinstance(error, dict) and error.get("kind") == "stage_execution_error":
            completed = error.get("completed")
            if isinstance(completed, list):
                for index, entry in enumerate(completed):
                    if isinstance(entry, dict) and isinstance(entry.get("stage"), str):
                        calls.append({"identity": {**base, "stage_ordinal": index},
                                      "stage_name": entry["stage"], "status": "called",
                                      "partial": True, "source_result": entry})
            attempted = error.get("attempted")
            if attempted in RUST_RUNNER_STAGES:
                index = RUST_RUNNER_STAGES.index(attempted)
                calls.append({"identity": {**base, "stage_ordinal": index},
                              "stage_name": attempted, "status": "failed",
                              "source_result": error})
        # Rust's typed stage outcomes are not numeric return codes. Do not
        # manufacture measurements from them; availability remains missing.
    return view(plans, calls, measurements, loads)


def view(plans: list[dict[str, Any]], calls: list[dict[str, Any]],
         measurements: list[dict[str, Any]],
         load_observations: list[dict[str, Any]] | None = None) -> dict[str, Any]:
    """Build a source-bound inventory, retaining missing, orphan and ambiguity."""
    def key(row: dict[str, Any]) -> tuple[Any, ...] | None:
        ident = row.get("identity")
        if not isinstance(ident, dict):
            return None
        path, digest, ordinal, stage, name = (ident.get("path"), ident.get("sha256"),
            ident.get("ordinal"), ident.get("stage_ordinal"), row.get("stage_name"))
        if (not isinstance(path, str) or not isinstance(digest, str) or len(digest) != 64 or
                type(ordinal) is not int or ordinal < 0 or type(stage) is not int or stage < 0 or
                not isinstance(name, str) or not name):
            return None
        return (path, digest, ordinal, stage, name)

    indexed: dict[str, dict[tuple[Any, ...], list[dict[str, Any]]]] = {}
    invalid: dict[str, list[dict[str, Any]]] = {}
    for label, rows in (("plan", plans), ("call", calls), ("measurement", measurements)):
        ix: dict[tuple[Any, ...], list[dict[str, Any]]] = defaultdict(list)
        invalid[label] = []
        for row in rows:
            if isinstance(row, dict) and "malformed_source_row" in row:
                invalid[label].append({"row": row, "status": "malformed"})
                continue
            k = key(row)
            if k is None:
                invalid[label].append({"row": row, "status": "malformed"})
            else:
                ix[k].append(row)
        indexed[label] = ix
    keys = set().union(*(set(ix) for ix in indexed.values()))
    rows = []
    for k in sorted(keys):
        components = {}
        for label, ix in indexed.items():
            matches = ix.get(k, [])
            components[label] = {"status": "missing" if not matches else
                "ambiguous" if len(matches) != 1 else "present",
                "rows": matches}
        rows.append({"identity": {"path": k[0], "sha256": k[1], "ordinal": k[2],
                                  "stage_ordinal": k[3]}, "stage_name": k[4],
                     "plan": components["plan"], "call": components["call"],
                     "measurement": components["measurement"]})
    known_plan = set(indexed["plan"])
    orphan = {label: [{"key": list(k), "rows": vals} for k, vals in ix.items()
                      if label != "plan" and k not in known_plan]
              for label, ix in indexed.items()}
    # Load records are producer observations, not per-stage calls; preserve
    # them in their own channel so load failure cannot be confused with omission.
    loads = []
    for item in load_observations or []:
        status = item.get("status") if isinstance(item, dict) else None
        loads.append({"row": item, "status": status if status in
                      {"success", "failure", "partial", "unavailable"} else "malformed"})
    return {"schema": SCHEMA, "rows": rows, "orphan": orphan, "malformed": invalid,
            "load": loads, "verdict": None}
