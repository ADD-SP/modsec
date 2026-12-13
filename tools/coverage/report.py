#!/usr/bin/env python3
"""Report Rust line coverage from `cargo llvm-cov export` JSON."""

import argparse
import json
import sys
from pathlib import Path

SCOPES = {
    "core_rule_engine": ("core", "engine", "transaction", "rule"),
    "lexer_parser": ("lexer", "parser", "syntax"),
    "operators_transformations_actions": ("operator", "transformation", "action"),
    "ffi": ("ffi",),
    "verification_tools": ("tools", "verification", "coverage"),
}


def classify(filename):
    path = filename.replace("\\", "/").lower()
    # Match whole path components only: substring matching silently misclassifies
    # names such as `actionable.rs`. Do not infer scope from generic `src`.
    parts = set(path.split("/"))
    return {scope for scope, tokens in SCOPES.items() if parts.intersection(tokens)}


def file_lines(file_entry):
    """Return executable line -> (covered, total) using llvm-cov segment regions."""
    segments = file_entry.get("segments", [])
    executable = {}
    for segment in segments:
        if len(segment) < 5:
            continue
        line, _column, count, has_count, region_entry = segment[:5]
        if has_count and region_entry:
            executable[int(line)] = executable.get(int(line), False) or int(count) > 0
    return executable


def report(document, source_root=None):
    files = {}
    for bundle in document.get("data", []):
        for entry in bundle.get("files", []):
            filename = entry.get("filename", "")
            if filename:
                files[filename] = file_lines(entry)
    totals = {name: [0, 0] for name in (*SCOPES, "overall")}
    unclassified = []
    for filename, lines in sorted(files.items()):
        scopes = classify(filename)
        covered_lines, total_lines = sum(lines.values()), len(lines)
        covered, total = totals["overall"]
        totals["overall"] = [covered + covered_lines, total + total_lines]
        if not scopes:
            unclassified.append(filename)
            continue
        for scope in scopes:
            covered, total = totals[scope]
            totals[scope] = [covered + covered_lines, total + total_lines]
    missing = []
    if source_root:
        root = Path(source_root)
        observed = set()
        for name in files:
            path = Path(name)
            observed.add((root / path).resolve() if not path.is_absolute() else path.resolve())
        for path in sorted(root.rglob("*.rs")):
            if path.resolve() not in observed:
                missing.append(str(path))
    result = {}
    for scope, (covered, total) in totals.items():
        result[scope] = {"covered_lines": covered, "total_lines": total,
                         "percentage": round(100 * covered / total, 2) if total else None,
                         "status": "available" if total else "unavailable"}
    return {"scopes": result, "unclassified_sources": unclassified, "missing_sources": missing}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("export_json", help="cargo llvm-cov export JSON file, or - for stdin")
    parser.add_argument("--source-root", help="also report Rust source files absent from export")
    args = parser.parse_args()
    try:
        source = sys.stdin if args.export_json == "-" else open(args.export_json, encoding="utf-8")
        with source:
            result = report(json.load(source), args.source_root)
    except (OSError, json.JSONDecodeError) as error:
        parser.error(str(error))
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
