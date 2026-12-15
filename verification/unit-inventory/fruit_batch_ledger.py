"""Bind fixed synthetic source files to the existing extractor discovery ledger."""
import hashlib
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import extract

CASES = (
    ("operators", {"type": "op", "name": "contains", "input": "apple", "param": "app", "ret": 1}),
    ("operators", {"type": "op", "name": "contains", "input": "pear", "param": "zzz", "ret": 0}),
    ("transformations", {"type": "tfn", "name": "lowercase", "input": "ApPlE", "output": "apple"}),
    ("transformations", {"type": "tfn", "name": "none", "input": "PeAr", "output": "PeAr"}),
    ("transformations", {"type": "tfn", "name": "lowercase", "input": "", "output": ""}),
)


def discover():
    """Return immutable source bytes and rows from the real extractor."""
    # Keep the source tree alive because discovery.source_root refers to it.
    temporary_directory = tempfile.TemporaryDirectory(prefix="synthetic-fruit-discovery-")
    root = Path(temporary_directory.name)
    sources = {}
    for category in ("operators", "transformations"):
        path = root / category / "fruit.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        cases = [case for kind, case in CASES if kind == category]
        raw = (json.dumps(cases, separators=(",", ":"), ensure_ascii=True) + "\n").encode("ascii")
        path.write_bytes(raw)
        relpath = path.relative_to(root).as_posix()
        sources[relpath] = {"bytes": raw, "sha256": hashlib.sha256(raw).hexdigest()}
    rows, _, ledger = extract.extract(root, "synthetic-fruit-five-case-v1")
    bindings = []
    for global_ordinal, row in enumerate(rows):
        source = sources[row["source"]]
        bindings.append({
            "global_ordinal": global_ordinal,
            "identity": {"category": row["category"], "path": row["source"], "ordinal": row["ordinal"]},
            "source_sha256": source["sha256"],
            "input_bytes": row["case"]["input"].encode("ascii"),
            "case": row["case"],
        })
    return {"sources": sources, "discovery": ledger, "bindings": bindings,
        "_temporary_directory": temporary_directory}

def accepts_changed_source(original: bytes, changed: bytes, expected_sha256: str) -> bool:
    """Whether changed bytes match an admitted digest."""
    return original != changed and hashlib.sha256(changed).hexdigest() == expected_sha256
