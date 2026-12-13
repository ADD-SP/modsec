#!/usr/bin/env python3
"""Fail-closed Cargo.lock age gate using captured crates.io publication records."""
import argparse
import datetime as dt
import json
import re
import sys
from pathlib import Path


def parse_lock(path):
    """Return (name, version) pairs for registry packages in Cargo.lock."""
    text = Path(path).read_text(encoding="utf-8")
    packages, current, in_package = [], {}, False
    for line in text.splitlines():
        if line == "[[package]]":
            if in_package:
                if current.get("source", "").startswith("registry+"):
                    packages.append((current.get("name"), current.get("version")))
            current, in_package = {}, True
        elif in_package:
            m = re.match(r'^(name|version|source)\s*=\s*"([^"]*)"\s*$', line)
            if m:
                current[m.group(1)] = m.group(2)
    if in_package and current.get("source", "").startswith("registry+"):
        packages.append((current.get("name"), current.get("version")))
    if any(not n or not v for n, v in packages):
        raise ValueError("Cargo.lock contains a registry package without name/version")
    return sorted(set(packages))


def utc(value):
    if not isinstance(value, str) or not value.endswith("Z"):
        raise ValueError(f"timestamp must be explicit UTC ISO-8601 ending in Z: {value!r}")
    try:
        parsed = dt.datetime.fromisoformat(value[:-1] + "+00:00")
    except ValueError as exc:
        raise ValueError(f"invalid UTC timestamp {value!r}") from exc
    if parsed.utcoffset() != dt.timedelta(0):
        raise ValueError(f"timestamp is not UTC: {value!r}")
    return parsed


def check(lock, evidence, introduced):
    at = utc(introduced)
    records = json.loads(Path(evidence).read_text(encoding="utf-8"))
    if not isinstance(records, dict):
        raise ValueError("evidence must be a JSON object keyed by 'name version'")
    packages = parse_lock(lock)
    failures = []
    for name, version in packages:
        key = f"{name} {version}"
        if key not in records:
            failures.append(f"{key}: missing publication evidence")
            continue
        rec = records[key]
        if not isinstance(rec, dict) or rec.get("source") != "crates.io" or "published_at" not in rec:
            failures.append(f"{key}: incomplete/untrusted publication evidence")
            continue
        try:
            published = utc(rec["published_at"])
        except ValueError as exc:
            failures.append(f"{key}: {exc}")
            continue
        age = at - published
        if age <= dt.timedelta(hours=336):
            failures.append(f"{key}: age {age} is not strictly greater than 336 hours")
    return packages, failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lock", default="Cargo.lock")
    parser.add_argument("--evidence", required=True, help="captured crates.io release publication records (JSON)")
    parser.add_argument("--introduced-at", required=True, help="explicit UTC instant, e.g. 2026-12-13T12:00:00Z")
    args = parser.parse_args()
    try:
        packages, failures = check(args.lock, args.evidence, args.introduced_at)
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2
    print(f"Checked {len(packages)} registry package versions.")
    for failure in failures:
        print(f"FAIL: {failure}")
    if failures:
        return 1
    print("PASS: all versions exceed 336 hours at introduction.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
