import io
import sqlite3
import tempfile
import unittest
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from ledger import export, ingest, parse_record


class LedgerTests(unittest.TestCase):
    def test_cross_source_exact_duplicate_and_order_multiplicity(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = sqlite3.connect(Path(tmp) / "ledger.db")
            a = b"53656352756c65456e67696e65204f6e\t474554,504f5354,474554\n"
            self.assertEqual(ingest(db, "quartz/a", io.BytesIO(a), 8),
                             {"records": 1, "faults": 0, "new_identities": 1, "duplicates": 0})
            self.assertEqual(ingest(db, "cedar/b", io.BytesIO(a), 8)["duplicates"], 1)
            variants = (b"53656352756c65456e67696e65204f6e\t474554,504f5354\n"
                        b"53656352756c65456e67696e65204f6e\t504f5354,474554,474554\n")
            self.assertEqual(ingest(db, "cedar/c", io.BytesIO(variants), 8)["new_identities"], 2)
            self.assertEqual(db.execute("select count(*) from records").fetchone()[0], 4)
            out = Path(tmp) / "export.jsonl"
            export(db, out)
            self.assertEqual(len(out.read_text().splitlines()), 4)

    def test_malformed_are_retained_faults(self):
        bad = b"\t\nabc\t\n6162\t414G\n6162\t41,,42\n"
        with tempfile.TemporaryDirectory() as tmp:
            db = sqlite3.connect(Path(tmp) / "ledger.db")
            result = ingest(db, "source", io.BytesIO(bad), 4)
            self.assertEqual((result["records"], result["faults"]), (4, 4))
            self.assertEqual(db.execute("select count(*) from records where fault is not null").fetchone()[0], 4)

    def test_crlf_and_empty_rejection(self):
        self.assertIsInstance(parse_record(b"6162\t\r\n"), str)
        self.assertEqual(parse_record(b"6162\t\n"), (b"ab", ()))

    def test_shard_count_is_database_invariant_across_reopen(self):
        record = b"53656352756c65456e67696e65204f6e\t474554,504f5354\n"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "ledger.db"
            with sqlite3.connect(path) as db:
                self.assertEqual(ingest(db, "source/one", io.BytesIO(record), 2)["new_identities"], 1)
                identity, shard = db.execute("SELECT identity,shard FROM records").fetchone()
            # A fresh connection represents a later ingestion session.
            with sqlite3.connect(path) as db:
                with self.assertRaisesRegex(ValueError, "shard count is 2"):
                    ingest(db, "source/two", io.BytesIO(record), 3)
                self.assertEqual(db.execute("SELECT count(*) FROM records").fetchone()[0], 1)
                self.assertEqual(ingest(db, "source/two", io.BytesIO(record), 2)["duplicates"], 1)
                self.assertEqual(db.execute("SELECT identity,shard FROM records ORDER BY id DESC LIMIT 1").fetchone(),
                                 (identity, shard))
                # Identical shard count remains valid after another reopen.
            with sqlite3.connect(path) as db:
                self.assertEqual(ingest(db, "source/three", io.BytesIO(record), 2)["duplicates"], 1)


if __name__ == "__main__":
    unittest.main()
