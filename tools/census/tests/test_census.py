import hashlib
import json
import tempfile
import unittest
from pathlib import Path

from census import census


class CensusTests(unittest.TestCase):
    def test_metadata_and_reconciliation_are_deterministic(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            cases = root / "test/test-cases/cases"
            data = root / "test/test-cases/data"
            cases.mkdir(parents=True)
            data.mkdir(parents=True)
            (root / "test/test-suite.in").write_text(
                "TESTS+=test/test-cases/cases/a.json\n"
                "TESTS+=test/test-cases/stale.json\n", encoding="utf-8")
            raw = b"[{},{}]"
            (cases / "a.json").write_bytes(raw)
            (cases / "unlisted.json").write_text("[{}]", encoding="utf-8")
            (data / "GeoIP2-City-Test-source.json").write_text(
                '[{"resource":true}]', encoding="utf-8")
            first = census(root)
            self.assertEqual(first, census(root))
            self.assertEqual([case["ordinal"] for case in first["cases"]
                              if case["source_path"].endswith("a.json")], [0, 1])
            self.assertEqual(first["sources"][0]["sha256"], hashlib.sha256(raw).hexdigest())
            self.assertEqual(first["unlisted_cases"], ["test/test-cases/cases/unlisted.json"])
            self.assertEqual(first["stale_runner_paths"], ["test/test-cases/stale.json"])
            self.assertEqual(first["auxiliary_paths"],
                             ["test/test-cases/data/GeoIP2-City-Test-source.json"])
            self.assertNotIn('"resource": true', json.dumps(first))

    def test_rejects_non_array_json(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            path = root / "test/test-cases/x.json"
            path.parent.mkdir(parents=True)
            path.write_text("{}", encoding="utf-8")
            (root / "test/test-suite.in").write_text("", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "not an array"):
                census(root)


if __name__ == "__main__":
    unittest.main()
