"""Passive, versioned lifecycle coverage view for retained producer rows.

This module joins declared calls and measured calls by source identity and stage
name. It never decides a paired comparison or repairs malformed evidence.
"""
from __future__ import annotations

from collections import defaultdict
from typing import Any

SCHEMA = "lifecycle-coverage-v1"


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
