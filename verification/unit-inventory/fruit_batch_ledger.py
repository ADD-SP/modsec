"""Bind five fixed synthetic byte inputs to the unit extractor discovery ledger.

This module performs discovery only; it does not execute either producer.
"""
import hashlib
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import extract

# Category, source filename, JSON case. Ordinals are assigned by extract.py.
CASES = (
    ("operators", "fruit.json", {"type": "op", "name": "contains", "input": "apple", "param": "app", "ret": 1}),
    ("operators", "fruit.json", {"type": "op", "name": "contains", "input": "pear", "param": "zzz", "ret": 0}),
    ("transformations", "fruit.json", {"type": "tfn", "name": "lowercase", "input": "ApPlE", "output": "apple"}),
    ("transformations", "fruit.json", {"type": "tfn", "name": "none", "input": "PeAr", "output": "PeAr"}),
    ("transformations", "fruit.json", {"type": "tfn", "name": "lowercase", "input": "", "output": ""}),
)


def discover():
    """Return exact source bytes, their digests and the extractor's real ledger."""
    with tempfile.TemporaryDirectory(prefix="synthetic-fruit-discovery-") as tmp:
        root = Path(tmp)
        path = root / "operators" / "fruit-mixed.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        cases = [case for _, _, case in CASES]
        raw = (json.dumps(cases, separators=(",", ":"), ensure_ascii=True) + "\n").encode("ascii")
        path.write_bytes(raw)
        sources = {"operators/fruit-mixed.json": {"bytes": raw, "sha256": hashlib.sha256(raw).hexdigest()}}
        rows, _, ledger = extract.extract(root, "synthetic-fruit-five-case-v1")
        bindings = []
        for row in rows:
            source = sources[row["source"]]
            bindings.append({"identity": {"category": row["category"], "path": row["source"], "ordinal": row["ordinal"]},
                             "source_sha256": source["sha256"], "input_bytes": row["case"]["input"].encode("ascii")})
        return {"sources": sources, "discovery": ledger, "bindings": bindings}


def accepts_changed_source(original: bytes, changed: bytes, expected_sha256: str) -> bool:
    """Whether bytes still match an admitted digest; no re-discovery or execution."""
    return original != changed and hashlib.sha256(changed).hexdigest() == expected_sha256
