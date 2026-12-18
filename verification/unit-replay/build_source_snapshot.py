#!/usr/bin/env python3
"""Build an authenticated offline snapshot of official unit JSON sources."""
import argparse
import base64
import hashlib
import json
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "verification/unit-inventory/sources.json"


def build(source_root: Path) -> dict:
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    records = []
    for item in manifest:
        rel = item.get("path")
        path = PurePosixPath(rel) if isinstance(rel, str) else None
        if not path or path.is_absolute() or ".." in path.parts or path.parts[0] != "operators":
            continue  # UNIT adapter is intentionally scoped to operator fixtures.
        raw = (source_root / Path(*path.parts)).read_bytes()
        digest = hashlib.sha256(raw).hexdigest()
        if digest != item["sha256"]:
            raise ValueError(f"source digest mismatch: {rel}")
        parsed = json.loads(raw)
        cases = parsed if isinstance(parsed, list) else parsed.get("cases") if isinstance(parsed, dict) else None
        if not isinstance(cases, list) or len(cases) != item["case_count"]:
            raise ValueError(f"source case count mismatch: {rel}")
        records.append({"category": "operators", "source": rel,
                        "sha256": digest, "bytes_base64": base64.b64encode(raw).decode("ascii")})
    return {"format": "modsec-unit-source-snapshot-v1", "sources": records}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source_root", type=Path,
                        help="root containing operators/*.json (e.g. official test-cases/secrules-language-tests)")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    snapshot = build(args.source_root)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(snapshot, sort_keys=True, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"sources={len(snapshot['sources'])} sha256={hashlib.sha256(args.output.read_bytes()).hexdigest()}")


if __name__ == "__main__":
    main()
