#!/usr/bin/env python3
"""Inventory pinned ModSecurity operator/transformation JSON fixtures."""
import argparse
import hashlib
import json
import base64
from pathlib import Path

CATEGORIES = ("operators", "transformations")


def extract(fixture_root: Path, source_revision: str | None = None,
            include_paths: set[str] | None = None) -> tuple[list[dict], list[dict], dict]:
    """Return legacy case/source rows and a lossless discovery ledger.

    `sources` remains the historical list format; the structured ledger accounts
    for file, case and discovery failures independently.
    """
    rows: list[dict] = []
    sources: list[dict] = []
    files: list[dict] = []
    root = fixture_root.resolve()
    for category in CATEGORIES:
        category_root = root / category
        root_record = {"category": category, "path": category,
                       "status": "enumerated", "enumeration_error": None}
        try:
            if not category_root.is_dir():
                raise OSError("category root is missing or not a directory")
            paths = sorted(category_root.rglob("*.json"), key=lambda p: p.relative_to(root).as_posix())
            if include_paths is not None:
                paths = [p for p in paths if p.relative_to(root).as_posix() in include_paths]
        except OSError as error:
            root_record.update(status="enumeration_error", enumeration_error=f"{type(error).__name__}: {error}")
            files.append(root_record)
            continue
        files.append(root_record)
        for path in paths:
            relpath = path.relative_to(root).as_posix()
            item = {"category": category, "path": relpath, "status": None,
                    "identity": {"relative_path": relpath}, "ordinal_base": 0,
                    "case_count": None, "cases": []}
            try:
                raw = path.read_bytes()
            except OSError as error:
                item.update(status="read_error", failure_category="unreadable_file",
                            error=f"{type(error).__name__}: {error}")
                files.append(item)
                continue
            digest = hashlib.sha256(raw).hexdigest()
            item["identity"]["sha256"] = digest
            item["sha256"] = digest
            try:
                parsed = json.loads(raw)
            except (UnicodeDecodeError, json.JSONDecodeError) as error:
                item.update(status="parse_error", failure_category="malformed_json",
                            error=f"{type(error).__name__}: {error}", raw_bytes_base64=base64.b64encode(raw).decode("ascii"))
                files.append(item)
                continue
            if not isinstance(parsed, list):
                item.update(status="unsupported", failure_category="unsupported_root_type",
                            observed_type=type(parsed).__name__, raw_value=parsed)
                files.append(item)
                continue
            # Keep the legacy extraction strict for malformed cases, but retain
            # each neighboring case and annotate the malformed element.
            item["case_count"] = len(parsed)
            for ordinal, case in enumerate(parsed):
                cid = {"relative_path": relpath, "sha256": digest, "ordinal": ordinal}
                if not isinstance(case, dict):
                    item["cases"].append({"ordinal": ordinal, "identity": cid,
                                          "status": "unsupported", "failure_category": "unsupported_case_type",
                                          "original_type": type(case).__name__, "original_value": case})
                    continue
                item["cases"].append({"ordinal": ordinal, "identity": cid, "status": "discovered", "case": case})
                rows.append({"category": category, "source": relpath, "ordinal": ordinal, "case": case})
            item["status"] = "discovered"
            item["discovered_case_count"] = sum(c["status"] == "discovered" for c in item["cases"])
            item["unresolved_case_count"] = len(parsed) - item["discovered_case_count"]
            sources.append({"path": relpath, "sha256": digest, "case_count": len(parsed)})
            files.append(item)
    ledger = {"schema_version": 1, "source_root": str(root), "source_revision": source_revision,
              "ordinal_base": 0, "counts": {"enumerated_files": sum("cases" in f for f in files),
              "discovered_cases": len(rows), "unresolved_cases": sum(int(f.get("unresolved_case_count", 0)) for f in files),
              "unresolved_files": sum(f.get("status") == "read_error" for f in files),
              "non_enumerable_roots": sum(f.get("status") == "enumeration_error" for f in files)},
              "files": files}
    return rows, sources, ledger


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture_root", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--source-revision", help="Explicit revision identifying source tree (for example a commit or archive digest)")
    args = parser.parse_args()
    rows, sources, ledger = extract(args.fixture_root, args.source_revision)
    args.output.mkdir(parents=True, exist_ok=True)
    with (args.output / "cases.jsonl").open("w", encoding="utf-8", newline="\n") as out:
        for row in rows:
            out.write(json.dumps(row, ensure_ascii=False, separators=(",", ":")) + "\n")
    (args.output / "sources.json").write_text(json.dumps(sources, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    (args.output / "discovery.json").write_text(json.dumps(ledger, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"{len(sources)} source files; {len(rows)} cases")


if __name__ == "__main__":
    main()
