import unittest

from reconcile import reconcile


def row(ordinal=0, revision="rev-A", content="same", **extra):
    return {"suite": "synthetic-suite", "revision": revision, "source": "synthetic/case", "ordinal": ordinal,
            "hash": "input-sha", "content_hash": content, **extra}


class ReconcileTests(unittest.TestCase):
    def test_clean_pair(self):
        result = reconcile([row()], [row()], [row()], "partial")
        self.assertEqual(result["usable_comparisons"], 1)
        self.assertEqual(result["issues"], [])

    def test_same_count_different_keys_and_missing_side(self):
        result = reconcile([row()], [row(1)], [], "unknown")
        kinds = [issue["type"] for issue in result["issues"]]
        self.assertIn("orphan", kinds)
        self.assertIn("missing", kinds)
        self.assertEqual(result["usable_comparisons"], 0)

    def test_invalid_discovery_and_duplicate(self):
        result = reconcile([row()], [row(), row()], [row()], "invented")
        kinds = [issue["type"] for issue in result["issues"]]
        self.assertIn("invalid_discovery_scope", kinds)
        self.assertIn("duplicate", kinds)

    def test_unhashable_identity_is_reported(self):
        malformed = row(ordinal=[])
        result = reconcile([malformed], [row()], [row()], "partial")
        invalid = [issue for issue in result["issues"] if issue["type"] == "invalid_row"]
        self.assertEqual(len(invalid), 1)
        self.assertEqual(invalid[0]["side"], "inventory")
        # Invalid inventory identity does not crash or fabricate a comparison.
        self.assertEqual(result["usable_comparisons"], 0)

    def test_hash_and_revision_mismatch(self):
        result = reconcile([row()], [row(content="left")], [row(content="right", revision="rev-B")], "partial")
        kinds = [issue["type"] for issue in result["issues"]]
        self.assertIn("revision_mismatch", kinds)
        self.assertIn("missing", kinds)

    def test_content_hash_mismatch(self):
        result = reconcile([row()], [row(content="left")], [row(content="right")], "complete")
        self.assertIn("content_mismatch", [issue["type"] for issue in result["issues"]])

    def test_missing_content_hash_on_both_sides_is_not_a_comparison(self):
        left, right = row(), row()
        del left["content_hash"]
        del right["content_hash"]
        result = reconcile([row()], [left], [right], "partial")
        issues = [issue for issue in result["issues"] if issue["type"] == "invalid_content_hash"]
        self.assertEqual({issue["side"] for issue in issues}, {"left", "right"})
        self.assertEqual(result["usable_comparisons"], 0)

    def test_missing_content_hash_on_one_side_is_not_a_comparison(self):
        left = row()
        del left["content_hash"]
        result = reconcile([row()], [left], [row()], "partial")
        issues = [issue for issue in result["issues"] if issue["type"] == "invalid_content_hash"]
        self.assertEqual([issue["side"] for issue in issues], ["left"])
        self.assertEqual(result["usable_comparisons"], 0)

    def test_terminal_error(self):
        result = reconcile([row()], [row(error="runner failure")], [row()], "partial")
        self.assertIn("error", [issue["type"] for issue in result["issues"]])
        self.assertEqual(result["usable_comparisons"], 0)


if __name__ == "__main__":
    unittest.main()
