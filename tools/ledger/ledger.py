#!/usr/bin/env python3
"""Auditable transport ledger for published bootstrap M1 records."""

import argparse
import hashlib
import json
import sqlite3
import sys
from pathlib import Path

PROFILE = "bootstrap-1"
WIRE = "M1"


def parse_record(raw):
    """Return (rule bytes, ordered method tuple) or a fault string."""
    if not raw.endswith(b"\n"):
        return "record is not LF-terminated"
    line = raw[:-1] if raw.endswith(b"\n") else raw
    if line.endswith(b"\r"):
        return "CRLF is not an M1 LF record"
    if line.count(b"\t") != 1:
        return "expected exactly one TAB separator"
    rule_hex, methods_hex = line.split(b"\t")
    if not rule_hex or len(rule_hex) % 2 or any(c not in b"0123456789abcdef" for c in rule_hex):
        return "rule field must be nonempty lowercase even-length hex"
    if methods_hex:
        fields = methods_hex.split(b",")
        if any(not field or len(field) % 2 or any(c not in b"0123456789abcdef" for c in field) for field in fields):
            return "methods must be comma-separated lowercase even-length hex"
        methods = tuple(bytes.fromhex(field.decode("ascii")) for field in fields)
    else:
        methods = ()
    return bytes.fromhex(rule_hex.decode("ascii")), methods


def init(db):
    db.executescript("""
      CREATE TABLE IF NOT EXISTS records(
        id INTEGER PRIMARY KEY, source TEXT NOT NULL, ordinal INTEGER NOT NULL,
        raw BLOB NOT NULL, fault TEXT, identity TEXT, shard INTEGER,
        UNIQUE(source, ordinal));
      CREATE INDEX IF NOT EXISTS records_identity ON records(identity);
      CREATE TABLE IF NOT EXISTS ledger_config(
        key TEXT PRIMARY KEY, value TEXT NOT NULL);
    """)


def ingest(db, source, stream, shards):
    if shards < 1:
        raise ValueError("shard count must be positive")
    init(db)
    configured = db.execute("SELECT value FROM ledger_config WHERE key='shards'").fetchone()
    if configured is None:
        populated = db.execute("SELECT EXISTS(SELECT 1 FROM records)").fetchone()[0]
        if populated:
            raise ValueError("existing ledger has no shard-count metadata; cannot safely infer it")
        db.execute("INSERT INTO ledger_config(key,value) VALUES('shards',?)", (str(shards),))
    elif int(configured[0]) != shards:
        raise ValueError(f"ledger shard count is {configured[0]}, not requested {shards}")
    counts = {"records": 0, "faults": 0, "new_identities": 0, "duplicates": 0}
    for ordinal, raw in enumerate(stream, 1):
        counts["records"] += 1
        parsed = parse_record(raw)
        if isinstance(parsed, str):
            db.execute("INSERT INTO records(source,ordinal,raw,fault) VALUES(?,?,?,?)",
                       (source, ordinal, raw, parsed))
            counts["faults"] += 1
            continue
        rule, methods = parsed
        identity_bytes = json.dumps([PROFILE, WIRE, rule.hex(), [m.hex() for m in methods]],
                                    separators=(",", ":")).encode("ascii")
        identity = hashlib.sha256(identity_bytes).hexdigest()
        exists = db.execute("SELECT 1 FROM records WHERE identity=? LIMIT 1", (identity,)).fetchone()
        db.execute("INSERT INTO records(source,ordinal,raw,identity,shard) VALUES(?,?,?,?,?)",
                   (source, ordinal, raw, identity, int(identity[:16], 16) % shards))
        counts["duplicates" if exists else "new_identities"] += 1
    db.commit()
    return counts


def export(db, destination, shard=None):
    query = "SELECT id,source,ordinal,raw,fault,identity,shard FROM records"
    args = ()
    if shard is not None:
        query += " WHERE shard=?"
        args = (shard,)
    query += " ORDER BY id"
    with open(destination, "w", encoding="utf-8", newline="\n") as out:
        for row in db.execute(query, args):
            ident, source, ordinal, raw, fault, identity, bucket = row
            obj = {"id": ident, "source": source, "ordinal": ordinal,
                   "raw_hex": bytes(raw).hex(), "fault": fault,
                   "identity": identity, "shard": bucket}
            out.write(json.dumps(obj, sort_keys=True, separators=(",", ":")) + "\n")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    add = sub.add_parser("ingest")
    add.add_argument("database", type=Path)
    add.add_argument("source", help="stable source label, e.g. quartz/seed-1")
    add.add_argument("file", type=Path)
    add.add_argument("--shards", type=int, default=64)
    exp = sub.add_parser("export")
    exp.add_argument("database", type=Path)
    exp.add_argument("output", type=Path)
    exp.add_argument("--shard", type=int)
    args = parser.parse_args(argv)
    if args.command == "ingest":
        if args.shards < 1:
            parser.error("--shards must be positive")
        with sqlite3.connect(args.database) as db, args.file.open("rb") as stream:
            counts = ingest(db, args.source, stream, args.shards)
        print(json.dumps(counts, sort_keys=True))
    else:
        with sqlite3.connect(args.database) as db:
            if args.shard is not None and args.shard < 0:
                parser.error("--shard must be nonnegative")
            export(db, args.output, args.shard)
    return 0


if __name__ == "__main__":
    sys.exit(main())
