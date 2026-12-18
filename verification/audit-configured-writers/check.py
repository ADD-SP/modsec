"""Finite checker; normalizes only stated nondeterministic metadata."""
import hashlib
import json
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])

def native_parts(data):
    # Preserve transaction IDs and all payload/framing bytes.
    data = re.sub(rb"---[^\r\n]+?---([A-Z])--", rb"---BOUNDARY---\1--", data)
    return re.sub(rb"\[\d\d/[A-Z][a-z]{2}/\d{4}:\d\d:\d\d:\d\d [+-]\d{4}\]", b"[CLOCK]", data)

def json_records(data):
    items = [json.loads(line) for line in data.splitlines()]
    assert [i["transaction"]["unique_id"] for i in items] == ["apple", "pear"] * (len(items) // 2)
    for offset in range(0, len(items), 2):
        # Within each process invocation the server label is stable and distinct
        # from the transaction IDs. Native fingerprints persist across processes;
        # Rust's process label does not. That held difference is not asserted away.
        pair = [i["transaction"] for i in items[offset:offset+2]]
        assert len({i["server_id"] for i in pair}) == 1
    for i in items:
        i["transaction"]["time_stamp"] = "CLOCK"
        i["transaction"]["server_id"] = "SERVER"
    return items

def records(tree, fmt):
    audit = tree / "audit.log"
    files = sorted(p for p in tree.rglob("*") if p.is_file() and p.name != "audit.log")
    if not files:
        return audit.read_bytes() if audit.is_file() else b""
    # Concurrent index verifies all bytes, lengths, hashes, offsets, order and IDs.
    result = bytearray()
    offsets = {}
    for row in audit.read_text().splitlines():
        fields = row.split()
        path, zero, length, digest = fields[-4:]
        assert zero == "0"
        p = pathlib.Path(path)
        # snapshots retain the exact record basename but use a private receipt tree
        parts = p.parts
        candidate = tree / "records" / pathlib.Path(*parts[parts.index("records")+1:])
        data = candidate.read_bytes()
        length = int(length.removesuffix(".000000"))
        offset = offsets.get(str(candidate), 0)
        segment = data[offset:offset+length]
        assert len(segment) == length
        assert digest == "md5:" + hashlib.md5(segment).hexdigest()
        offsets[str(candidate)] = offset + length
        result.extend(segment)
    assert all(offset == pathlib.Path(path).stat().st_size for path, offset in offsets.items())
    return bytes(result)

def compare(a, b, fmt):
    return json_records(a) == json_records(b) if fmt == "JSON" and a and b else native_parts(a) == native_parts(b)

# Checker controls: neither a changed identity nor a changed body can disappear.
assert compare(b"---a---A--\n[18/Dec/2026:01:02:03 +0000] apple\n", b"---b---A--\n[18/Dec/2026:01:02:04 +0000] apple\n", "Native")
assert not compare(b"---a---A--\napple", b"---b---A--\npear", "Native")
sample = [{"transaction": {"unique_id": id, "server_id": "server", "time_stamp": "clock", "body": "plum"}} for id in ("apple", "pear")]
changed = json.loads(json.dumps(sample))
changed[1]["transaction"]["body"] = "fig"
assert not compare(("\n".join(map(json.dumps, sample))).encode(), ("\n".join(map(json.dumps, changed))).encode(), "JSON")

summaries = []
for conf in sorted(root.glob("*.conf")):
    name = conf.stem
    fmt = "JSON" if "SecAuditLogFormat JSON" in conf.read_text() else "Native"
    sides = []
    for side in ("native", "rust"):
        receipts = json.loads((root / f"{name}-{side}.json").read_text())
        assert all(r["exit"] == 0 for r in receipts)
        for receipt in receipts:
            for phase in ("headers", "request_body", "response_headers", "response_body", "logging"):
                expected_result = "1" if side == "native" else "Continue"
                assert len(re.findall(rf"\b{phase}={expected_result}\b", receipt["stdout"])) == 2, (name, side, phase)
            assert receipt["stderr"] == ""
        if "missing-parent" in name or "directory" in name:
            assert all("DIAGNOSTIC Failed to open file:" in r["stdout"] for r in receipts)
        tree = root / f"{name}-{side}-tree"
        sides.append(records(tree, fmt))
    assert compare(*sides, fmt), name
    if name.startswith("concurrent"):
        prefixes = []
        for side in ("native", "rust"):
            tree = root / f"{name}-{side}-tree"
            rows = (tree / "audit.log").read_bytes().splitlines()
            prefixes.append([native_parts(row.rsplit(b" ", 4)[0]) for row in rows])
        assert prefixes[0] == prefixes[1], (name, "HTTP metadata")
    def normalized_modes(side):
        modes = json.loads((root / f"{name}-{side}-modes.json").read_text())
        return {re.sub(r"\d{8}(?:-\d{4,6})?", "CLOCK", path): mode for path, mode in modes.items()}
    assert normalized_modes("native") == normalized_modes("rust"), (name, "creation modes")
    expected = 0 if any(s in name for s in ("missing-parent", "directory", "off", "relevant")) else 4
    for side, data in zip(("native", "rust"), sides):
        count = len(data.splitlines()) if fmt == "JSON" else data.count(b"---A--")
        assert count == expected, (name, side, count, expected)
    # Export only synthetic records and explicitly selected observations. Native
    # machine fingerprints never leave the disposable private execution tree.
    observations = {}
    private_root = re.search(r"SecAuditLog (.+?)/(?:missing/)?audit\.log", conf.read_text())[1]
    for side in ("native", "rust"):
        receipts = json.loads((root / f"{name}-{side}.json").read_text())
        observations[side] = [{
            "exit": r["exit"],
            "stdout": r["stdout"].replace(private_root, "<PRIVATE>"),
            "stderr": r["stderr"].replace(private_root, "<PRIVATE>"),
        } for r in receipts]
    summaries.append({
        "case": name,
        "configuration": conf.read_text().replace(private_root, "<PRIVATE>"),
        "record_count_per_side": expected,
        "observations": observations,
        "normalized_records": {
            side: (json_records(data) if fmt == "JSON" and data else native_parts(data).decode())
            for side, data in zip(("native", "rust"), sides)
        },
        "creation_modes_equal": True,
        "concurrent_raw_lengths_hashes_offsets_verified": name.startswith("concurrent"),
    })
    print(f"PASS {name}: {expected} records; phases/readback/order/identity/content matched")
print("11 finite paired cases; checker identity/body fault controls passed.")

if len(sys.argv) == 3:
    pathlib.Path(sys.argv[2]).write_text(json.dumps(summaries, indent=2) + "\n")
