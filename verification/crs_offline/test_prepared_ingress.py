import unittest

from prepared_ingress import ingress


class PreparedIngressKAT(unittest.TestCase):
    def test_binding_and_failure_preservation(self):
        root = "/synthetic/fruit"
        digest = "a" * 64
        inv = {"files": [{"path": "a/kiwi.yaml", "sha256": digest,
                          "tests": [{"ordinal": 0, "identity": {"path": "a/kiwi.yaml", "ordinal": 0,
                                                                        "sha256": digest},
                                     "stages": [{"ordinal": 0}]}]},
                         {"path": "b/kiwi.yaml", "sha256": "b" * 64}]}
        records = [
            {"path": "a/kiwi.yaml", "ordinal": 0, "stage_ordinal": 0, "sha256": digest,
             "root_binding": root, "digest_binding": "inventory", "status": "ok",
             "returncode": 0, "native_returncode": 0, "assertions": {"status": "unknown"}},
            {"path": root + "/a/kiwi.yaml", "ordinal": 0, "sha256": digest,
             "root_binding": root, "digest_binding": "inventory", "returncode": 7,
             "native_returncode": 3},
            {"path": "b/kiwi.yaml", "ordinal": 0, "sha256": "a" * 64,
             "root_binding": root, "digest_binding": "inventory"},
            {"path": "orphan.yaml", "ordinal": 0, "sha256": digest,
             "root_binding": root, "digest_binding": "inventory"},
            {"path": "a/kiwi.yaml", "ordinal": True, "sha256": digest,
             "root_binding": root, "digest_binding": "inventory"},
            {"path": "a/kiwi.yaml", "ordinal": 0, "sha256": digest,
             "root_binding": "/wrong", "digest_binding": "inventory"},
            {"path": "a/kiwi.yaml", "ordinal": 0,
             "root_binding": root, "digest_binding": "inventory"},
            {"path": "a/kiwi.yaml", "ordinal": 999, "stage_ordinal": 0, "sha256": digest,
             "root_binding": root, "digest_binding": "inventory"},
            {"path": "a/kiwi.yaml", "ordinal": 0, "stage_ordinal": 999, "sha256": digest,
             "root_binding": root, "digest_binding": "inventory"},
            {"basename": "kiwi.yaml", "ordinal": 0, "sha256": digest,
             "root_binding": root, "digest_binding": "inventory"},
            "unknown producer record",
        ]
        result = ingress(inv, records, root=root, digest_source="inventory")
        rows = result["records"]
        self.assertEqual(rows[0]["identity"], {"path": "a/kiwi.yaml", "ordinal": 0,
                                                 "sha256": digest, "stage_ordinal": 0})
        self.assertEqual(rows[1]["identity"]["path"], "a/kiwi.yaml")
        self.assertEqual(rows[1]["returncode"], 7)
        self.assertEqual(rows[1]["native_returncode"], 3)
        self.assertEqual(rows[0]["assertions"], {"status": "unknown"})
        self.assertTrue(all(row["identity"] is None for row in rows[2:]))
        self.assertIn("test_ordinal_not_in_inventory", rows[7]["reasons"])
        self.assertIn("stage_ordinal_not_in_inventory", rows[8]["reasons"])
        self.assertEqual(rows[0]["original"], records[0])
        self.assertEqual(result["predicate_evaluation"], "not_performed")


if __name__ == "__main__":
    unittest.main()
