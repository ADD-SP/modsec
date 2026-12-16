#!/usr/bin/env python3
"""Verify passive declarations binding the approved fixed startup profile.

This checks metadata only: it never opens included source files or implies reads.
"""
import argparse
import hashlib
import json
from pathlib import Path

FIXED = Path(__file__).with_name("fixed-startup-profile.conf")
EXPECTED_LENGTH = 2165
EXPECTED_SHA256 = "0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165"
EXPECTED_INVENTORY_DECLARATION_SHA256 = "d651b9d178409542e0debaae1c5e4605ea6aa27b5eb6c1dd31fd21845b8c4528"
SETTINGS = ["SecRuleEngine On", "SecRequestBodyAccess On",
            "SecRequestBodyLimit 13107200", "SecRequestBodyNoFilesLimit 131072",
            "SecResponseBodyAccess On"]


def verify(profile: Path, inventory: dict, generated: dict | None = None) -> dict:
    raw = profile.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    lines = raw.decode("utf-8").splitlines()
    includes, settings = lines[:-5], lines[-5:]
    declared = inventory.get("sources", {})
    declared_order = inventory.get("ordered_includes", [])
    paths = [line.removeprefix("Include ") for line in includes
             if line.startswith("Include ")]
    expected_paths = [str(Path(inventory["source_root"]) / item) for item in declared_order]
    if (len(raw) != EXPECTED_LENGTH or digest != EXPECTED_SHA256 or
            len(paths) != 28 or len(paths) != len(includes) or settings != SETTINGS):
        raise ValueError("fixed profile identity, include shape, or settings mismatch")
    relative = [Path(p).relative_to(inventory["source_root"]).as_posix() for p in paths]
    if relative != declared_order or paths != expected_paths:
        raise ValueError("fixed profile ordered paths differ from inventory declaration")
    if set(declared) != set(relative):
        raise ValueError("inventory digest declaration is partial or inconsistent")
    inv_digest = hashlib.sha256(json.dumps(
        {"ordered_includes": declared_order, "sources": declared},
        sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    if inv_digest != EXPECTED_INVENTORY_DECLARATION_SHA256:
        raise ValueError("inventory declaration digest differs from checked-in declaration")
    return {"schema": "crs-fixed-profile-declaration-v1", "profile": {
        "path": str(profile), "length": len(raw), "sha256": digest,
        "ordered_include_count": len(paths), "ordered_paths": paths,
        "trailing_settings": settings},
        "inventory_declaration": {"path": "initial-profile-manifest.json",
            "sha256": inv_digest, "ordered_file_digests": [
                {"path": p, "sha256": declared[p]} for p in relative]},
        "provenance": {"upstream_revision": inventory.get("upstream_commit"),
            "availability": "declared only; checkout provenance unavailable"},
        "other_declarations": {"generated_root": {
            "sha256": (generated or {}).get("generated_profile_sha256", "unavailable"),
            "distinct_from_measured_fixed_profile": True},
            "harness": inventory.get("official_harness_configuration", {}),
            "distinct_from_measured_fixed_profile": True},
        "native_source_reads": "unavailable", "actual_load": "not established",
        "later_stage_connection": "not established"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inventory", type=Path, default=Path(__file__).with_name("initial-profile-manifest.json"))
    parser.add_argument("--profile", type=Path, default=FIXED)
    args = parser.parse_args()
    try:
        inv = json.loads(args.inventory.read_text())
        result = verify(args.profile, inv)
    except (OSError, ValueError, KeyError, json.JSONDecodeError) as error:
        parser.error(str(error))
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
