import importlib.util
import pathlib
import subprocess
import sys
import unittest


SCRIPT = pathlib.Path(__file__).with_name("generate_rules.py")
SPEC = importlib.util.spec_from_file_location("generate_rules", SCRIPT)
MODULE = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class GeneratorTests(unittest.TestCase):
    def test_seed_reproducibility_and_count(self):
        self.assertEqual(MODULE.generate(42, 5, "grammar"), MODULE.generate(42, 5, "grammar"))
        self.assertEqual(5, len(MODULE.generate(42, 5, "grammar")))

    def test_output_is_rule_data_and_contains_required_directive(self):
        for mode in ("grammar", "combinations"):
            rows = MODULE.generate(9, 20, mode)
            self.assertTrue(all(row.rule.startswith("SecRule ") for row in rows))
            self.assertTrue(all(row.mode == mode for row in rows))
        self.assertEqual(20, len(MODULE.generate(9, 20, "mutations")))

    def test_cli_jsonl(self):
        result = subprocess.run([sys.executable, str(SCRIPT), "--seed", "4", "--count", "2"], check=True, text=True, capture_output=True)
        self.assertEqual(2, len(result.stdout.splitlines()))
        self.assertIn('"rule": "SecRule ', result.stdout)

    def test_negative_count_rejected(self):
        result = subprocess.run([sys.executable, str(SCRIPT), "--seed", "4", "--count", "-1"], text=True, capture_output=True)
        self.assertNotEqual(0, result.returncode)


if __name__ == "__main__":
    unittest.main()
