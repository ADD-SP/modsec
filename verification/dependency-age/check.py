#!/usr/bin/env python3
"""Fail-closed Cargo.lock age gate using captured crates.io publication records."""
import argparse
import datetime as dt
import json
import sys
import tomllib
from pathlib import Path


def parse_lock(path):
    """Return (name, version) pairs for registry packages in Cargo.lock."""
    try:
        document = tomllib.loads(Path(path).read_text(encoding="utf-8"))
    except (tomllib.TOMLDecodeError, UnicodeDecodeError) as exc:
        raise ValueError(f"invalid Cargo.lock TOML: {exc}") from exc
    entries = document.get("package")
    if not isinstance(entries, list) or not entries:
        raise ValueError("Cargo.lock has no valid [[package]] entries")
    packages = []
    for entry in entries:
        if not isinstance(entry, dict) or not isinstance(entry.get("name"), str) or not isinstance(entry.get("version"), str):
            raise ValueError("Cargo.lock contains a package without string name/version")
        source = entry.get("source")
        if source is None:
            continue
        if source != "registry+https://github.com/rust-lang/crates.io-index":
            raise ValueError(f"unsupported Cargo.lock package source (cannot verify publication age): {source}")
        packages.append((entry["name"], entry["version"]))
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
