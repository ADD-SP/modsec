#!/usr/bin/env python3
"""Bounded ordinary receipt checker; no engine imports or subprocesses."""
import hashlib
import re
from pathlib import Path


class InvalidReceipt(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise InvalidReceipt(message)


def normalized(record):
    record = re.sub(rb"---[^\n]+---([AZ])--", rb"---BOUNDARY---\1--", record)
    return re.sub(rb"\[\d\d/\w{3}/\d{4}:\d\d:\d\d:\d\d [+-]\d{4}\]", b"[TIME]", record)


def inspect_case(name, block):
    files = dict(re.findall(rb"^FILE ([^\n]+)\n(.*?)^END_FILE\n", block, re.M | re.S))
    require(len(files) == len(re.findall(rb"^FILE ", block, re.M)), "duplicate file receipt")
    modes = dict(re.findall(rb"^MODE ([^\n]+) ([0-7]+)\n", block, re.M))
    index_name = b"secondary.log" if name in (b"secondary", b"secondary-only") else b"index.log"
    if name == b"off":
        require(not files and not modes, "Off must not initialize writer")
        return []
    if name == b"storage-only":
        require(len(files) == 2 and all(key.startswith(b"records/") for key in files), "storage-only must retain two records and no indexes")
        return sorted((b"", normalized(value)) for value in files.values())
    require(index_name in files, "missing initialized index")
    if name == b"secondary":
        require(files.get(b"index.log") == b"", "primary should remain empty with secondary configured")
    records = {key: value for key, value in files.items() if key.startswith(b"records/")}
    consumed = {key: 0 for key in records}
    observations = []
    for line in files[index_name].splitlines():
        match = re.fullmatch(rb"(.*) ([^ ]+/records/[^ ]+) 0 (\d+)\.000000 md5:([0-9a-f]{32})", line)
        require(match is not None, "invalid native HTTP index schema")
        prefix, path, length, digest = match.groups()
        relative = b"records/" + path.split(b"/records/", 1)[1]
        require(relative in records, "index path has no record")
        start = consumed[relative]
        end = start + int(length)
        record = records[relative][start:end]
        require(len(record) == int(length), "indexed length exceeds record bytes")
        require(hashlib.md5(record).hexdigest().encode() == digest, "digest disagrees with indexed record segment")
        consumed[relative] = end
        require(record.count(b"---A--") == 1 and record.count(b"---Z--") == 1, "missing or repeated AZ sections")
        observations.append((normalized(prefix), normalized(record)))
    require(all(consumed[key] == len(value) for key, value in records.items()), "unindexed record bytes")
    require(len(observations) == (0 if name == b"relevant" else 2), "unexpected row count")
    for path, mode in modes.items():
        if path.startswith(b"records"):
            expected = b"600" if name == b"modes" else b"640"
            if path not in records:
                expected = b"700" if name == b"modes" else b"750"
            require(mode == expected, "record/directory permissions differ")
    return observations


def inspect(data):
    cases = re.findall(rb"^CASE ([^\n]+)\n(.*?)^END_CASE\n", data, re.M | re.S)
    require([name for name, _ in cases] == [b"plain", b"repeat", b"reopen", b"secondary", b"secondary-only", b"storage-only", b"modes", b"off", b"relevant"], "incomplete case manifest")
    return {name: inspect_case(name, block) for name, block in cases}


def self_test(native):
    # Known-answer normalization retains distinct identities and endpoint facts.
    require(normalized(b"---abc---A--\n[18/Dec/2026:12:00:00 +0000] apple") == b"---BOUNDARY---A--\n[TIME] apple", "normalization control")
    require(normalized(b"apple") != normalized(b"pear"), "identity control")
    # Broken receipt controls exercise the actual validator, not a second parser.
    for broken in [native.replace(b"CASE plain", b"CASE absent", 1),
                   re.sub(rb"md5:[0-9a-f]{32}", b"md5:" + b"0" * 32, native, count=1),
                   native.replace(b"END_CASE", b"NOT_END_CASE", 1)]:
        try:
            inspect(broken)
        except InvalidReceipt:
            continue
        raise InvalidReceipt("known broken receipt was accepted")


if __name__ == "__main__":
    here = Path(__file__).resolve().parent
    native = (here / "native-after.txt").read_bytes()
    rust = (here / "rust-after.txt").read_bytes()
    self_test(native)
    left, right = inspect(native), inspect(rust)
    require(left == right, "ordinary native/Rust semantic observations differ")
    print("PASS: 9 ordinary cases; 14 stored transactions (12 indexed); matched normalized AZ/HTTP facts, append/reopen, secondary routing, Off/RelevantOnly and modes")
    print("PASS: normalization known-answer and 3 broken-receipt controls")
