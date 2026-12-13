#!/usr/bin/env python3
"""Offline reader for the unmodified CRS 4.31.0 regression fixtures.

This adapter only turns YAML fixtures into JSON records. It never sends requests
or judges engine behavior. The suite's input maps and output assertions are kept
verbatim in each record.
"""
import argparse
import json
from pathlib import Path
import sys

try:
    import yaml
except ImportError as exc:
    raise SystemExit("PyYAML is required to read CRS YAML fixtures; install it in the isolated verification environment") from exc


def unsupported(test):
    """Identify unsupported/malformed structures without dropping assertions."""
    if not isinstance(test, dict):
        return ["test is not a mapping"]
    issues = []
    known_test_keys = {"test_id", "desc", "stages"}
    for key in test:
        if key not in known_test_keys:
            issues.append(f"unsupported test assertion/field {key}")
    if not isinstance(test.get("stages"), list) or not test["stages"]:
        issues.append("missing or invalid stages list")
        return issues
    for index, stage in enumerate(test["stages"]):
        if not isinstance(stage, dict) or "input" not in stage:
            issues.append(f"stage {index}: missing input")
            continue
        if not isinstance(stage["input"], dict):
            issues.append(f"stage {index}: input is not a mapping")
        for key in stage:
            if key not in {"input", "output"}:
                issues.append(f"stage {index}: unsupported stage assertion/field {key}")
        output = stage.get("output", {})
        if not isinstance(output, dict):
            issues.append(f"stage {index}: output is not a mapping")
            continue
        for key in output:
            if key not in {"status", "log"}:
                issues.append(f"stage {index}: unsupported output assertion/field {key}")
        if "status" in output and type(output["status"]) is not int:
            issues.append(f"stage {index}: status expectation is not an integer")
        log = output.get("log", {})
        if log and not isinstance(log, dict):
            issues.append(f"stage {index}: log expectation is not a mapping")
            continue
        if isinstance(log, dict):
            known = {"expect_ids", "no_expect_ids", "match_regex", "no_match_regex"}
            for key in log:
                if key not in known:
                    issues.append(f"stage {index}: unsupported log assertion {key}")
                elif key in {"expect_ids", "no_expect_ids"} and not isinstance(log[key], list):
                    issues.append(f"stage {index}: {key} expectation is not a list")
                elif key in {"match_regex", "no_match_regex"} and not (
                    isinstance(log[key], str)
                    or isinstance(log[key], list) and all(isinstance(item, str) for item in log[key])
                ):
                    issues.append(f"stage {index}: {key} expectation is not a string or string list")
    return issues


def records(root):
    # Walk explicitly rather than using rglob: pathlib does not descend into
    # symlinked directories, which would otherwise make their fixtures vanish
    # without an unsupported record. Never follow links outside this tree.
    if root.is_symlink():
        yield {"fixture": ".", "unsupported": ["suite root is a symlink; refusing to follow it"]}
        return
    paths = []
    pending = [root]
    while pending:
        directory = pending.pop()
        try:
            entries = sorted(directory.iterdir(), key=lambda item: item.name)
        except OSError as exc:
            paths.append((directory, f"fixture directory read error: {exc}"))
            continue
        for path in entries:
            if path.is_symlink():
                if path.suffix == ".yaml" or path.is_dir():
                    paths.append((path, "symlink fixture not read"))
            elif path.is_dir():
                pending.append(path)
            elif path.suffix == ".yaml":
                paths.append((path, None))
    for path, path_error in sorted(paths, key=lambda item: item[0].relative_to(root).as_posix()):
        if path_error:
            yield {"fixture": path.relative_to(root).as_posix(), "unsupported": [path_error]}
            continue
        try:
            with path.open(encoding="utf-8") as stream:
                document = yaml.safe_load(stream)
        except (OSError, UnicodeError, yaml.YAMLError) as exc:
            yield {"fixture": path.relative_to(root).as_posix(), "unsupported": [f"fixture parse/read error: {exc}"], "raw": None}
            continue
        if not isinstance(document, dict) or not isinstance(document.get("tests"), list):
            yield {"fixture": path.relative_to(root).as_posix(), "unsupported": ["fixture lacks tests list"], "raw": document}
            continue
        for test in document["tests"]:
            if not isinstance(test, dict):
                yield {"fixture": path.relative_to(root).as_posix(), "rule_id": None, "test_id": None,
                       "description": None, "stages": None, "unsupported": unsupported(test), "raw": test}
                continue
            meta = document.get("meta")
            issues = unsupported(test)
            if "meta" in document and not isinstance(meta, dict):
                issues.append("fixture meta is not a mapping")
            yield {
                "fixture": path.relative_to(root).as_posix(),
                "rule_id": meta.get("rule_id") if isinstance(meta, dict) else None,
                "test_id": test.get("test_id"),
                "description": test.get("desc"),
                "stages": test.get("stages"),
                "unsupported": issues,
                # Keep the complete test mapping, including unknown fields and
                # their values, so downstream tooling can inspect assertions
                # this transport does not understand.
                "raw": test,
            }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("suite", type=Path, help="CRS tests/regression/tests directory")
    args = parser.parse_args()
    if args.suite.is_symlink():
        parser.error(f"suite root must not be a symlink: {args.suite}")
    if not args.suite.is_dir():
        parser.error(f"not a directory: {args.suite}")
    for record in records(args.suite):
        print(json.dumps(record, ensure_ascii=False, separators=(",", ":")))


if __name__ == "__main__":
    main()
