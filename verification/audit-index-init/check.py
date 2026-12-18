"""Finite receipt checks only; not a random or official-test adapter."""
import hashlib
import pathlib
import re
import sys


def normalize(record):
    record = re.sub(rb"(?m)^---[^\n]+---([AZ])--$", rb"---BOUNDARY---\1--", record)
    return re.sub(rb"\[\d\d/\w+/\d{4}:\d\d:\d\d:\d\d [+-]\d{4}\]", b"[TIME]", record)


def validate(row, record):
    prefix, path, offset, length, digest = row.rsplit(" ", 4)
    assert offset == "0"
    assert length == f"{len(record)}.000000"
    assert digest == "md5:" + hashlib.md5(record).hexdigest()
    identity = prefix.rsplit(" ", 2)[1]
    assert path.endswith("-" + identity)
    assert (" " + identity + " ").encode() in record
    return identity, re.sub(r"\[[^]]+\]", "[TIME]", prefix), normalize(record)


def self_test():
    assert hashlib.md5(b"abc").hexdigest() == "900150983cd24fb0d6963f7d28e17f72"
    record = b"---seed---A--\n[TIME] apple endpoint\n\n---seed---Z--\n\n"
    row = f'host apple - /records/time-apple 0 {len(record)}.000000 md5:{hashlib.md5(record).hexdigest()}'
    assert validate(row, record)[0] == "apple"
    assert normalize(record) == b"---BOUNDARY---A--\n[TIME] apple endpoint\n\n---BOUNDARY---Z--\n\n"
    for faulty_row, faulty_record in [(row.replace("md5:", "md5:0"), record), (row, record + b"x"), (row.replace("time-apple", "time-pear"), record)]:
        try:
            validate(faulty_row, faulty_record)
        except AssertionError:
            continue
        raise AssertionError("fault control was not detected")
    assert normalize(record) != normalize(record.replace(b"apple", b"pear"))


def tree(root):
    return {str(p.relative_to(root)): None if p.is_dir() else p.read_bytes()
            for p in root.rglob("*")}


def check(root):
    for case in ("healthy", "missing-primary", "missing-secondary", "directory-primary", "directory-secondary", "missing-storage-parent", "blocked-storage-parent"):
        native = (root / f"{case}-native.txt").read_text()
        rust = (root / f"{case}-rust.txt").read_text()
        assert native.startswith("EXIT 0\n") and rust.startswith("EXIT 0\n")
        assert "LOAD 0\n" in native and "LOAD accepted\n" in rust
        assert native.count("headers=1 logging=1") == 2
        assert rust.count("headers=Ok(Continue) logging=Ok(Continue)") == 2
        if case != "healthy":
            message = "Not able to create directory:" if "storage-parent" in case else "Failed to open file:"
            assert message in native and message in rust
            assert tree(root / f"{case}-native-tree") == tree(root / f"{case}-rust-tree")
        else:
            results = []
            for side in ("native", "rust"):
                snapshot = root / f"{case}-{side}-tree"
                rows = (snapshot / "index.log").read_text().splitlines()
                assert len(rows) == 2
                facts = {}
                for row in rows:
                    path = row.rsplit(" ", 4)[1]
                    record = (snapshot / "records" / path.split("/records/", 1)[1]).read_bytes()
                    identity, prefix, normalized = validate(row, record)
                    assert identity not in facts
                    facts[identity] = (prefix, normalized)
                assert set(facts) == {"apple", "pear"}
                assert len(list((snapshot / "records").rglob("*-apple"))) == 1
                assert len(list((snapshot / "records").rglob("*-pear"))) == 1
                results.append(facts)
            assert results[0] == results[1]
        print(f"PASS {case}")


self_test()
print("PASS known-answer and three corruption controls")
if len(sys.argv) == 2:
    check(pathlib.Path(sys.argv[1]))
