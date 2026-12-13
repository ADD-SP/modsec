#!/usr/bin/env python3
"""Report Rust line coverage from `cargo llvm-cov --json` output."""

import argparse
import json
import sys
from pathlib import Path

# Explicit repository-relative crate roots. Do not infer ownership from generic
# names such as `rule`, `action`, or `tools` elsewhere in a path.
SCOPE_PATHS = {
    "core_rule_engine": ("crates/engine",),
    "lexer_parser": ("crates/lexer", "crates/parser"),
    "operators_transformations_actions": (
        "crates/operator", "crates/operators", "crates/transformation",
        "crates/transformations", "crates/action", "crates/actions",
    ),
    "ffi": ("crates/ffi",),
    "verification_tools": ("tools/verification", "tools/verify", "tools/coverage"),
}


def classify(filename):
    path = filename.replace("\\", "/").lower().strip("/")
    parts = path.split("/")
    return {
        scope for scope, roots in SCOPE_PATHS.items()
        if any(any(parts[index:index + len(root.split("/"))] == root.split("/")
                   for index in range(len(parts))) for root in roots)
    }


def file_lines(file_entry):
    """Return executable line -> (covered, total) using llvm-cov segment regions."""
    if not isinstance(file_entry, dict):
        raise ValueError("file entry must be an object")
    filename = file_entry.get("filename")
    segments = file_entry.get("segments")
    if not isinstance(filename, str) or not filename:
        raise ValueError("file entry must have a non-empty filename")
    if not isinstance(segments, list):
        raise ValueError(f"file entry {filename!r} must have a segments array")
    executable = {}
    for segment in segments:
        if (not isinstance(segment, list) or len(segment) < 5
                or type(segment[0]) is not int or type(segment[2]) is not int
                or type(segment[3]) is not bool or type(segment[4]) is not bool):
            raise ValueError(f"file entry {filename!r} contains malformed segment")
        line, _column, count, has_count, region_entry = segment[:5]
        if has_count and region_entry:
            executable[int(line)] = executable.get(int(line), False) or int(count) > 0
    return executable


def report(document, source_root=None):
    if not isinstance(document, dict) or not isinstance(document.get("data"), list):
        raise ValueError("expected llvm-cov JSON object with a data array")
    files = {}
    for bundle in document.get("data", []):
        if not isinstance(bundle, dict) or not isinstance(bundle.get("files"), list):
            raise ValueError("each llvm-cov data bundle must contain a files array")
        for entry in bundle["files"]:
            lines = file_lines(entry)
            filename = entry["filename"]
            path = Path(filename)
            if not path.is_absolute() and source_root:
                canonical = (Path(source_root) / path).resolve()
            else:
                canonical = (path if path.is_absolute() else Path.cwd() / path).resolve()
            if canonical in files:
                raise ValueError(f"duplicate canonical source path in llvm-cov export: {canonical}")
            files[canonical] = (filename, lines)
    totals = {name: [0, 0] for name in (*SCOPE_PATHS, "overall")}
    unclassified = []
    for canonical, (filename, lines) in sorted(files.items(), key=lambda item: str(item[0])):
        scopes = classify(filename)
        if len(scopes) > 1:
            raise ValueError(f"source path matches multiple explicit scopes: {filename}")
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
        observed.update(files)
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
    parser.add_argument("export_json", help="cargo llvm-cov --json output file, or - for stdin")
    parser.add_argument("--source-root", help="also report Rust source files absent from export")
    args = parser.parse_args()
    try:
        source = sys.stdin if args.export_json == "-" else open(args.export_json, encoding="utf-8")
        with source:
            result = report(json.load(source), args.source_root)
    except (OSError, json.JSONDecodeError, ValueError, TypeError) as error:
        parser.error(str(error))
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
