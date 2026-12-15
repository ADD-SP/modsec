#!/usr/bin/env python3
"""Pair independently supplied native/Rust stored log-channel observations.

Reporting only: no fixture parsing, runner invocation, or result inference from
callbacks, status, transport, or expected predicates.
"""
from __future__ import annotations

from collections import defaultdict
from typing import Any


def _nat(value: object) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and value >= 0


def _key(row: object) -> tuple[object, ...] | None:
    if not isinstance(row, dict):
        return None
    path, digest = row.get("path"), row.get("sha256")
    ordinal, stage = row.get("ordinal"), row.get("stage_ordinal")
    producer = row.get("producer")
    if (not isinstance(path, str) or not isinstance(digest, str) or
            not _nat(ordinal) or not _nat(stage) or not isinstance(producer, str) or not producer):
        return None
    return path, digest, ordinal, stage, producer


def _assertions(expectation: object, actual: object) -> list[dict[str, Any]]:
    if not isinstance(expectation, dict):
        return []
    log = expectation.get("log")
    if not isinstance(log, dict):
        return []
    result = []
    for name in ("expect_id", "expect_ids", "no_expect_id", "no_expect_ids"):
        if name not in log:
            continue
        raw = log[name]
        values = raw if isinstance(raw, list) else [raw]
        for index, expected in enumerate(values):
            valid = _nat(expected)
            present = expected in actual if valid and isinstance(actual, list) else False
            passed = (present if name.startswith("expect") else not present)
            result.append({"predicate": name, "index": index, "expected": expected,
                           "disposition": ("passed" if passed else "failed") if valid else "malformed"})
    return result


def paired_report(inventory: dict[str, Any], native: list[Any], rust: list[Any]) -> dict[str, Any]:
    """Join each producer independently to inventory; never cross-assign rows."""
    sources = {"native": native, "rust": rust}
    indexed: dict[str, dict[tuple[object, ...], list[dict[str, Any]]]] = {}
    malformed: dict[str, list[dict[str, Any]]] = {}
    for name, records in sources.items():
        groups: dict[tuple[object, ...], list[tuple[int, dict[str, Any]]]] = defaultdict(list)
        bad = []
        for i, record in enumerate(records):
            key = _key(record)
            if key is None:
                bad.append({"index": i, "raw": record})
            else:
                groups[key].append((i, record))
        indexed[name], malformed[name] = groups, bad

    rows = []
    consumed: dict[str, set[int]] = {"native": set(), "rust": set()}
    for file in inventory.get("files", []):
        if not isinstance(file, dict):
            continue
        for test in file.get("tests", []):
            if not isinstance(test, dict):
                continue
            identity = test.get("identity", {})
            for stage in test.get("stages", []):
                if not isinstance(stage, dict):
                    continue
                stage_id = stage.get("identity", {})
                common = (identity.get("path"), identity.get("sha256"), identity.get("ordinal"), stage.get("ordinal")) if isinstance(identity, dict) else ()
                paired = {}
                for producer in ("native", "rust"):
                    key = (*common, producer)
                    found = indexed[producer].get(key, [])
                    observations = []
                    for index, record in found:
                        consumed[producer].add(index)
                        # Negative assertions are meaningful only after explicit
                        # completion and a stored-channel observation at logging.
                        ready = (record.get("logging_completed") is True and
                                 record.get("native_stage_boundary") is True and
                                 record.get("stored_channel_observed") is True and
                                 isinstance(record.get("actual_ordered_ids"), list) and
                                 all(_nat(v) for v in record["actual_ordered_ids"]))
                        if record.get("status") in {"missing", "not_found"}:
                            status = "missing"
                        elif record.get("status") in {"unsupported", "not_supported"}:
                            status = "unsupported"
                        elif ready:
                            status = "complete"
                        else:
                            status = "incomplete_or_unattested"
                        observations.append({"raw": record, "observation_status": status,
                                             "actual_ordered_ids": record.get("actual_ordered_ids") if ready else None,
                                             "assertions": _assertions(stage.get("expectation"), record.get("actual_ordered_ids")) if status == "complete" and ready else []})
                    paired[producer] = observations
                comparable = (len(paired["native"]) == 1 and len(paired["rust"]) == 1 and
                              paired["native"][0]["observation_status"] == "complete" and
                              paired["rust"][0]["observation_status"] == "complete")
                comparison = ("equal" if paired["native"][0]["actual_ordered_ids"] == paired["rust"][0]["actual_ordered_ids"] else "different") if comparable else "unavailable"
                rows.append({"identity": stage_id, "native": paired["native"], "rust": paired["rust"],
                             "actual_ids_comparison": comparison})
    unmatched = {}
    for producer in ("native", "rust"):
        unmatched[producer] = [
            {"index": index, "key": list(key), "raw": record,
             "reason": "valid_identity_key_not_present_in_inventory"}
            for key, records in indexed[producer].items()
            for index, record in records if index not in consumed[producer]
        ]
    return {"mode": "reporting_only", "predicate_evaluation": "stored_log_ids_only_after_completed_logging_and_stage_boundary",
            "actual_ordered_ids_include_duplicates": True, "rows": rows, "malformed": malformed,
            "unmatched": unmatched}
