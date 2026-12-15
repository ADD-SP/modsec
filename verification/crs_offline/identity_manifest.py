#!/usr/bin/env python3
"""Opt-in, load-only identity evidence for the fixed CRS admission profiles.

This records file identities, not parser admission or native source reads.
"""
import argparse
import hashlib
import json
from pathlib import Path
import profile

DIRECTIVES = ("SecRuleEngine On", "SecRequestBodyAccess On",
              "SecResponseBodyAccess On", "SecRequestBodyLimit 13107200",
              "SecRequestBodyNoFilesLimit 131072")


def identity(path: Path, requested: str) -> dict:
    resolved = path.resolve(strict=True)
    data = resolved.read_bytes()
    return {"requested_path": requested, "resolved_path": str(resolved),
            "ancestry": [str(p) for p in reversed((resolved, *resolved.parents))],
            "length": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def build(crs: Path, installed: Path) -> dict:
    crs, installed = crs.resolve(strict=True), installed.resolve(strict=True)
    entries = [identity(installed, str(installed))]
    # Bind setup and ordered 27 rules in the fixed generated profile; do not
    # interpret included files or claim they were read by either engine.
    requested = [crs / "crs-setup.conf.example"] + [crs / "rules" / n for n in profile.RULES]
    entries.extend(identity(p, str(p)) for p in requested)
    return {"schema": "crs-load-identity-v1", "mode": "load-only",
            "profile": list(DIRECTIVES), "installed_source": entries[0],
            "ordered_profile_sources": entries[1:],
            "claims": {"reference_admission": "not established by identity hashes",
                       "external_file_manifest": "listed sources only; not native read telemetry",
                       "native_source_reads": "not observed"}}


def write_startup_profile(output: Path, crs: Path, installed: Path) -> None:
    """Write the fixed shared startup directives followed by installed and CRS includes."""
    crs, installed = crs.resolve(strict=True), installed.resolve(strict=True)
    includes = [installed, crs / "crs-setup.conf.example"] + [
        crs / "rules" / name for name in profile.RULES]
    for path in includes:
        if not path.is_file():
            raise FileNotFoundError(path)
    output.write_text("\n".join([*DIRECTIVES, *(f"Include {p}" for p in includes)]) + "\n")


def verify_reads(manifest: dict, reads: list[dict]) -> bool:
    """Compare native observed reads to immutable manifest identities in order.

    A receipt is evidence of reads only when it carries strong content SHA-256;
    the external manifest alone never implies that a source was read.
    """
    expected = [manifest["installed_source"], *manifest["ordered_profile_sources"]]
    return len(reads) == len(expected) and all(
        all(read.get(key) == item[key] for key in
            ("requested_path", "resolved_path", "ancestry", "length", "sha256"))
        for read, item in zip(reads, expected))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("crs", type=Path); parser.add_argument("installed", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result = build(args.crs, args.installed)
    args.output.write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
