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


def discover(snapshots=None, *, source_root=None, source_revision=None, include_paths=None):
    """Discover synthetic sources, optionally from explicit byte snapshots.

    ``snapshots`` is a mapping of safe relative source names to bytes. It is
    copied before writing, so producers and discovery share the same admitted
    immutable byte values rather than consulting module-level case data.
    """
    # Keep the source tree alive because discovery.source_root refers to it.
    temporary_directory = tempfile.TemporaryDirectory(prefix="synthetic-fruit-discovery-")
    root = Path(temporary_directory.name)
    if snapshots is None:
        supplied = {}
        for category in ("operators", "transformations"):
            cases = [case for kind, case in CASES if kind == category]
            supplied[f"{category}/fruit.json"] = (json.dumps(
                cases, separators=(",", ":"), ensure_ascii=True) + "\n").encode("ascii")
    else:
        supplied = dict(snapshots)
    if not supplied or any(not isinstance(name, str) or not isinstance(raw, bytes)
                           or Path(name).is_absolute() or ".." in Path(name).parts
                           for name, raw in supplied.items()):
        temporary_directory.cleanup()
        raise ValueError("snapshots must map safe relative names to bytes")
    sources = {}
    for name, raw in supplied.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        relpath = path.relative_to(root).as_posix()
        sources[relpath] = {"bytes": raw, "sha256": hashlib.sha256(raw).hexdigest()}
    discovery_root = Path(source_root).resolve() if source_root is not None else root
    revision = source_revision or "synthetic-fruit-five-case-v1"
    rows, _, ledger = extract.extract(discovery_root, revision, include_paths)
    bindings = []
    for global_ordinal, row in enumerate(rows):
        source = sources.get(row["source"])
        if source is None:
            source = {"sha256": hashlib.sha256((discovery_root / row["source"]).read_bytes()).hexdigest()}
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
