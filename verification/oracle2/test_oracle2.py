import json
import unittest

from generate import generate
from differential import normalize


class GeneratorTests(unittest.TestCase):
    def test_seed_reproducibility_and_deduplication(self):
        self.assertEqual(generate(7, 50), generate(7, 50))
        cases = generate(7, 50)
        self.assertEqual(len({json.dumps(c, sort_keys=True) for c in cases}), len(cases))

    def test_mutation_is_explicit(self):
        cases = generate(3, 100, 1.0)
        self.assertTrue(all(c["expected_mutation"] == "invalid-directive" for c in cases))
        self.assertTrue(all("SecRulx" in c["rules"] for c in cases))

    def test_count_validation(self):
        with self.assertRaises(ValueError):
            generate(1, -1)


class NormalizationTests(unittest.TestCase):
    def test_only_documented_volatile_fields_are_ignored(self):
        self.assertEqual(normalize({"timestamp": 4, "transaction_id": "a", "status": 403}),
                         normalize({"timestamp": 5, "transaction_id": "b", "status": 403}))
        self.assertNotEqual(normalize({"status": 403}), normalize({"status": 200}))


if __name__ == "__main__":
    unittest.main()
