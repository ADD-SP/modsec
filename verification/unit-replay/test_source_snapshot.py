import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import build_source_snapshot as builder


class SnapshotBuilderTests(unittest.TestCase):
    def test_official_local_fixture_snapshot_is_complete_and_digest_bound(self):
        root = Path("/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests")
        if not root.is_dir():
            self.skipTest("authorized offline v3.0.17 fixture tree unavailable")
        snapshot = builder.build(root)
        self.assertEqual(snapshot["format"], "modsec-unit-source-snapshot-v1")
        self.assertEqual(len(snapshot["sources"]), 29)
        cases = 0
        for source in snapshot["sources"]:
            import base64
            raw = base64.b64decode(source["bytes_base64"], validate=True)
            self.assertEqual(hashlib.sha256(raw).hexdigest(), source["sha256"])
            parsed = json.loads(raw)
            cases += len(parsed if isinstance(parsed, list) else parsed["cases"])
        self.assertEqual(cases, 3955)

    def test_changed_source_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "operators"
            source.mkdir()
            (source / "beginsWith.json").write_text("[]")
            with self.assertRaisesRegex(ValueError, "source digest mismatch"):
                builder.build(Path(tmp))


if __name__ == "__main__":
    unittest.main()
