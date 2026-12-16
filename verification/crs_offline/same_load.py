#!/usr/bin/env python3
"""Bind fixed startup declaration to caller-supplied measured load receipts.

This reporting helper never launches an engine or infers reads from declarations.
"""
from __future__ import annotations
import hashlib
from pathlib import Path
from typing import Any
from fixed_declaration import FIXED, verify

def same_load(profile: Path, inventory: dict[str, Any], run_id: str,
              receipts: list[dict[str, Any]]) -> dict[str, Any]:
    """Join observations only where exact run, fixed root/digest and instance agree.

    A receipt must carry producer, run_id, load_instance, declaration digest,
    observed settings, observations and native read receipts. Empty/missing native
    read receipts remain explicitly unavailable; declaration entries are not reads.
    """
    if not isinstance(run_id, str) or not run_id or not isinstance(receipts, list):
        raise ValueError("run identity and receipt list required")
    declaration = verify(profile, inventory)
    root = Path(inventory["source_root"]).resolve(strict=True)
    expected_root = Path(inventory["source_root"])
    if not expected_root.is_absolute() or str(root) != str(expected_root):
        raise ValueError("source root must be existing canonical absolute path")
    digest = declaration["profile"]["sha256"]
    instances: dict[tuple[str, str], dict[str, Any]] = {}
    for row in receipts:
        if not isinstance(row, dict): raise ValueError("malformed receipt")
        producer, instance = row.get("producer"), row.get("load_instance")
        if (row.get("run_id") != run_id or row.get("root") != str(root) or
            row.get("declaration_sha256") != digest or
            not isinstance(producer, str) or not producer or
            not isinstance(instance, str) or not instance):
            raise ValueError("mixed run, root, declaration or missing instance")
        key = (producer, instance)
        if key in instances: raise ValueError("duplicate load instance receipt")
        observations = row.get("observations")
        if (not isinstance(observations, list) or not observations or
                any(not isinstance(item, dict) or not item for item in observations)):
            raise ValueError("partial observations")
        # Existing clients have no authenticated source-read receipt schema.
        # Never promote arbitrary caller dictionaries to source-read evidence.
        native_reads = row.get("native_read_receipts")
        if native_reads is not None:
            raise ValueError("native source-read receipt unavailable from existing clients")
        instances[key] = {"load_instance": instance, "observations": observations,
            "native_source_reads": "unavailable",
            "effective_settings": row.get("effective_settings", "unavailable"),
            "read_receipts": "unavailable"}
    # This entry point is the paired fixed-profile check for the existing Rust
    # and native clients. A single producer is incomplete evidence, not a
    # successful same-load comparison. Their instance IDs remain distinct.
    if {producer for producer, _instance in instances} != {"rust", "native"}:
        raise ValueError("partial evidence: both rust and native instances required")
    return {"schema":"crs-fixed-same-load-v1", "declaration":declaration,
            "run_id":run_id, "source_root":str(root), "instances":instances,
            "join_limit":"observations joined only to their producer load instance; no transaction attribution"}
