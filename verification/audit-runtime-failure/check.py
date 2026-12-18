"""Known-answer assertions over public outputs and unmodified local audit files."""
import hashlib
import pathlib
import sys


def check(root):
    for case, rows, failures in (("healthy", 2, 0), ("blocked-day", 0, 2),
                                 ("blocked-minute", 0, 2), ("directory-record", 1, 1)):
        for side in ("native", "rust"):
            text = (root / f"{case}-{side}.txt").read_text()
            assert text.startswith("EXIT 0\n"), (case, side, "exit")
            if side == "native":
                assert "LOAD 0\nDIAGNOSTIC \n" in text
                assert text.count("headers=1 logging=1") == 2
                if failures:
                    assert "REPEAT 1\n" in text
            else:
                assert "LOAD accepted\n" in text and "Err(" not in text
                assert text.count("headers=Ok(Continue) logging=Ok(Continue)") == 2
                assert text.count("RUNTIME DIAGNOSTIC Io") == failures
                if failures:
                    assert "REPEAT Ok(Continue)\nRETAINED 1\n" in text
            tree = root / f"{case}-{side}-tree"
            index = (tree / "index.log").read_text().splitlines()
            assert len(index) == rows, (case, side, "index count", len(index))
            for row in index:
                fields = row.split()
                # Absolute original temp paths are retained in raw rows. Snapshots
                # preserve their final records/relative suffix after tree cleanup.
                suffix = fields[-4].split("/records/", 1)[1]
                data = (tree / "records" / suffix).read_bytes()
                assert data.endswith(b"---Z--\n\n")
                assert fields[-3] == "0"
                assert fields[-2] == f"{len(data)}.000000"
                assert fields[-1] == "md5:" + hashlib.md5(data).hexdigest()
            debug = (tree / "debug.log").read_text()
            expected = failures + (1 if failures and side == "native" else 0)
            assert debug.count("Cannot save the audit log:") == expected
            for entry in (tree / "records").rglob("*"):
                if entry.is_file() and (case == "blocked-day" or case == "blocked-minute"):
                    assert entry.read_bytes() == b"garden\n"
    print("PASS four finite cases; phase returns, diagnostics, retry boundary, index/record bytes/digests")


if __name__ == "__main__":
    check(pathlib.Path(sys.argv[1]))
