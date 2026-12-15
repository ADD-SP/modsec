#!/usr/bin/env python3
"""Pure, conservative identity ingress for already prepared producer records."""
from __future__ import annotations

from pathlib import Path, PurePosixPath
from typing import Any


def _ordinal(value: object) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and value >= 0


def ingress(inventory: dict[str, Any], records: list[Any], *, root: str,
            digest_source: str) -> dict[str, Any]:
    """Bind record paths to inventory identities; never derive or evaluate assertions.

    Producer envelope requires ``root_binding`` and ``digest_binding`` strings
    exactly matching caller attestations. Records may carry absolute paths under
    root or root-relative paths. Digest must be explicitly present and match.
    """
    root_path = Path(root).resolve()
    by_path: dict[str, list[dict[str, Any]]] = {}
    for item in inventory.get("files", []):
        if isinstance(item, dict) and isinstance(item.get("path"), str):
            by_path.setdefault(item["path"], []).append(item)
    rows = []
    for index, record in enumerate(records):
        reasons: list[str] = []
        matched = None
        if not isinstance(record, dict):
            reasons.append("unsupported_record")
            original = record
        else:
            original = record
            if record.get("root_binding") != root:
                reasons.append("root_unattested")
            if record.get("digest_binding") != digest_source:
                reasons.append("digest_source_unattested")
            raw_path = record.get("path", record.get("fixture"))
            rel = None
            if isinstance(raw_path, str):
                candidate = Path(raw_path)
                try:
                    if candidate.is_absolute():
                        rel = candidate.resolve().relative_to(root_path).as_posix()
                    else:
                        posix = PurePosixPath(raw_path)
                        if not posix.is_absolute() and ".." not in posix.parts:
                            rel = posix.as_posix()
                except (ValueError, OSError):
                    pass
            if rel is None:
                reasons.append("invalid_or_outside_root_path")
            ordinal = record.get("ordinal")
            if not _ordinal(ordinal):
                reasons.append("invalid_ordinal")
            stage = record.get("stage_ordinal", record.get("stage_index"))
            if stage is not None and not _ordinal(stage):
                reasons.append("invalid_stage_ordinal")
            digest = record.get("sha256", record.get("fixture_sha256"))
            if not isinstance(digest, str):
                reasons.append("missing_digest")
            elif rel is not None:
                candidates = [f for f in by_path.get(rel, []) if f.get("sha256") == digest]
                if not candidates:
                    reasons.append("digest_mismatch_or_orphan")
                elif len(candidates) > 1:
                    reasons.append("duplicate_inventory_identity")
                else:
                    tests = candidates[0].get("tests", [])
                    matching_tests = [test for test in tests if isinstance(test, dict)
                                      and test.get("ordinal") == ordinal
                                      and not isinstance(test.get("ordinal"), bool)
                                      and isinstance(test.get("identity"), dict)
                                      and test["identity"].get("sha256") == digest
                                      and test["identity"].get("path") == rel]
                    if not matching_tests:
                        reasons.append("test_ordinal_not_in_inventory")
                    elif stage is not None and not any(
                            isinstance(item, dict) and item.get("ordinal") == stage
                            and not isinstance(item.get("ordinal"), bool)
                            for item in matching_tests[0].get("stages", [])):
                        reasons.append("stage_ordinal_not_in_inventory")
                    elif not reasons:
                        matched = {"path": rel, "ordinal": ordinal, "sha256": digest,
                                   **({"stage_ordinal": stage} if stage is not None else {})}
        rows.append({"index": index, "original": original, "identity": matched,
                     "ingress_status": "bound" if matched is not None else "unbound",
                     "reasons": reasons,
                     "producer_status": (record.get("status") if isinstance(record, dict) else None),
                     "returncode": (record.get("returncode") if isinstance(record, dict) else None),
                     "native_returncode": (record.get("native_returncode") if isinstance(record, dict) else None),
                     "assertions": (record.get("assertions") if isinstance(record, dict) else None)})
    return {"mode": "reporting_only", "predicate_evaluation": "not_performed",
            "root_binding": root, "digest_binding": digest_source, "records": rows}
