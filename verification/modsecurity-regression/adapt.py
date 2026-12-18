#!/usr/bin/env python3
"""Extract immutable ModSecurity regression fixtures into auditable case records.

This is a staging adapter, not an execution or compatibility verdict. It reads the
upstream JSON verbatim and never rewrites source fixtures or their assertions.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path
from typing import Any


class _ObjectPairs(list):
    """JSON object member sequence, used to avoid dict's duplicate-key loss."""


def _project_json(value: Any, *, header_members: bool = False) -> Any:
    if isinstance(value, _ObjectPairs):
        if header_members:
            projected = []
            for key, member in value:
                if not isinstance(key, str) or not isinstance(member, str):
                    raise ValueError("request.headers members must be string pairs")
                projected.append([key, member])
            return projected
        result = {}
        for key, member in value:
            if key in result:
                raise ValueError(f"duplicate JSON object key outside request.headers: {key!r}")
            result[key] = (
                _project_request(member) if key in ("request", "response") and isinstance(member, _ObjectPairs)
                else _project_json(member)
            )
        return result
    if isinstance(value, list):
        return [_project_json(item) for item in value]
    return value


def _project_request(value: _ObjectPairs) -> dict[str, Any]:
    result = {}
    for key, member in value:
        if key in result:
            raise ValueError(f"duplicate JSON object key outside request.headers: {key!r}")
        result[key] = (
            _project_json(member, header_members=True) if key == "headers"
            else _project_json(member)
        )
    return result


def extract(path: Path, root: Path | None = None) -> list[dict[str, Any]]:
    """Extract one file. Case-shape errors reject this file; I/O/JSON errors
    are file-level failures. The caller supplies a stable inventory root when
    available; direct legacy calls use the file's parent.
    """
    raw = path.read_bytes()
    fixtures = _project_json(json.loads(raw, object_pairs_hook=_ObjectPairs))
    # YAJL_GET_NUMBER exposes the original lexical number, not a float rendering.
    lexical = _project_json(json.loads(raw, object_pairs_hook=_ObjectPairs,
                                       parse_int=str, parse_float=str))
    if not isinstance(fixtures, list):
        raise ValueError(f"{path}: top-level fixture must be a JSON array")
    source = path.resolve().relative_to((root or path.parent).resolve()).as_posix()
    source_hash = hashlib.sha256(raw).hexdigest()
    records = []
    failures = []
    for index, fixture in enumerate(fixtures, start=1):
        if not isinstance(fixture, dict):
            failures.append((index, "case must be an object"))
            continue
        if "expected" not in fixture:
            failures.append((index, "case has no upstream expected assertion"))
            continue
        request = fixture.get("request", {})
        version = request.get("http_version") if isinstance(request, dict) else None
        version_token = (lexical[index - 1]["request"]["http_version"]
                         if type(version) in (int, float) else None)
        records.append({
            "request_http_version_token": version_token,
            "case_id": f"{source}#{index}",
            "source": source,
            "source_sha256": source_hash,
            "ordinal": index,
            "input": {key: fixture.get(key) for key in ("rules", "client", "server", "request", "response")},
            "input_presence": {key: key in fixture for key in ("rules", "client", "server", "request", "response")},
            "expected": fixture["expected"],
            # Retain every upstream field (including execution controls and
            # optional metadata) without interpreting or filtering it.
            "metadata": fixture,
            # Actual results are populated only by a future public-API runner.
            "actual": {"status": "not_run"},
            "assertion": "not_run",
        })
    if failures:
        raise CaseFailures(path, source, source_hash, len(fixtures), records, failures)
    return records


def stage(path: Path, root: Path | None = None) -> dict[str, Any]:
    """Return a failure-preserving per-file entry and supported case records."""
    try:
        records = extract(path, root)
        source = path.resolve().relative_to((root or path.parent).resolve()).as_posix()
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        return ({"source": source, "sha256": digest,
                 "status": "empty" if not records else "supported",
                 "original": len(records), "supported": len(records), "failed": 0,
                 "case_failures": []}, records)
    except CaseFailures as error:
        return ({"source": error.source, "sha256": error.digest, "status": "partial",
                 "original": error.total, "supported": len(error.records),
                 "failed": len(error.failures), "case_failures": [
                     {"ordinal": n, "error": message} for n, message in error.failures]}, error.records)
    except OSError as error:
        return ({"source": str(path), "sha256": None, "status": "read_error",
                 "original": None, "supported": 0, "failed": None, "error": str(error)}, [])
    except (ValueError, json.JSONDecodeError) as error:
        return ({"source": str(path), "sha256": None, "status": "malformed",
                 "original": None, "supported": 0, "failed": None, "error": str(error)}, [])


class CaseFailures(ValueError):
    """A source file with valid siblings and individually invalid cases."""
    def __init__(self, path, source, digest, total, records, failures):
        super().__init__(f"{path}: {len(failures)} invalid case(s): " + "; ".join(
            f"case {ordinal}: {message}" for ordinal, message in failures))
        self.source, self.digest, self.total = source, digest, total
        self.records, self.failures = records, failures


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixtures", nargs="+", type=Path)
    parser.add_argument(
        "--root", type=Path, default=Path.cwd(),
        help="stable inventory root for relative case IDs (default: current directory)",
    )
    parser.add_argument("--output", type=Path, help="write JSONL records (default: stdout)")
    parser.add_argument("--inventory", type=Path, help="write structured inventory/failure summary JSON")
    args = parser.parse_args(argv)
    # Root is intentionally independent of the invocation's fixture set:
    # adding/removing files must never rename an existing case.
    paths = sorted((path.resolve() for path in args.fixtures), key=lambda p: p.as_posix())
    root = args.root.resolve()
    records: list[dict[str, Any]] = []
    failures = 0
    files = []
    for fixture in paths:
        try:
            found = extract(fixture, root)
            records.extend(found)
            files.append({"source": fixture.relative_to(root).as_posix(), "sha256": hashlib.sha256(fixture.read_bytes()).hexdigest(), "status": "empty" if not found else "supported", "original": 0 if not found else len(found), "supported": len(found), "failed": 0})
        except CaseFailures as error:
            records.extend(error.records)
            failures += len(error.failures)
            files.append({"source": error.source, "sha256": error.digest, "status": "partial", "original": error.total, "supported": len(error.records), "failed": len(error.failures), "case_failures": [{"ordinal": n, "error": msg} for n, msg in error.failures]})
            for n, msg in error.failures:
                print(f"{fixture}#{n}: case failure: {msg}", file=sys.stderr)
        except (OSError, ValueError, json.JSONDecodeError) as error:
            print(f"{fixture}: file failure: {error}", file=sys.stderr)
            failures += 1
            files.append({"source": str(fixture), "sha256": None, "status": "read_error" if isinstance(error, OSError) else "malformed", "original": None, "supported": 0, "failed": None, "error": str(error)})
    rendered = "".join(json.dumps(record, sort_keys=True) + "\n" for record in records)
    if args.output:
        args.output.write_text(rendered, encoding="utf-8")
    else:
        print(rendered, end="")
    if args.inventory:
        summary = {"files": files, "totals": {"original": sum(f["original"] or 0 for f in files), "supported": sum(f["supported"] for f in files), "failed": sum(f["failed"] or 0 for f in files), "unresolved_files": sum(f["original"] is None for f in files)}}
        args.inventory.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
