import importlib.util
import sys
import unittest
from pathlib import Path

MODULE = Path(__file__).parents[2] / "tools/oracle_beta/generator.py"
SPEC = importlib.util.spec_from_file_location("oracle_generator", MODULE)
assert SPEC and SPEC.loader
generator = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = generator
SPEC.loader.exec_module(generator)


class GeneratorTests(unittest.TestCase):
    def test_seed_reproduces_complete_cases(self):
        self.assertEqual(list(generator.generate(17, 20)), list(generator.generate(17, 20)))

    def test_case_is_complete_and_synthetic(self):
        case = next(generator.generate(4, 1))
        self.assertIn("SecRule ", case.rule)
        self.assertIn('"id:', case.rule)
        self.assertEqual(case.transaction["REQUEST_METHOD"], "GET")
        self.assertEqual(case.ordinal, 0)

    def test_negative_count_rejected(self):
        with self.assertRaises(ValueError):
            list(generator.generate(1, -1))


if __name__ == "__main__":
    unittest.main()
