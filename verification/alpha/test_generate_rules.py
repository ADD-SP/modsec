import importlib.util
import pathlib
import re
import subprocess
import sys
import tracemalloc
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

    def test_iterator_is_deterministic_and_constant_memory(self):
        self.assertEqual(list(MODULE.iter_cases(12, 4, "grammar")), list(MODULE.iter_cases(12, 4, "grammar")))
        tracemalloc.start()
        count = sum(1 for _ in MODULE.iter_cases(12, 100_000, "combinations"))
        _, peak = tracemalloc.get_traced_memory()
        tracemalloc.stop()
        self.assertEqual(100_000, count)
        # A full batch of Case objects would be tens of megabytes; the iterator
        # should retain only the current row and generator state.
        self.assertLess(peak, 256_000)

    def test_cli_streams_without_calling_materializing_helper(self):
        original = MODULE.generate
        MODULE.generate = lambda *args: (_ for _ in ()).throw(AssertionError("materialized batch"))
        try:
            from contextlib import redirect_stdout
            from io import StringIO
            output = StringIO()
            with redirect_stdout(output):
                self.assertEqual(0, MODULE.main(["--seed", "4", "--count", "2"]))
            self.assertEqual(2, len(output.getvalue().splitlines()))
        finally:
            MODULE.generate = original

    def test_output_is_rule_data_and_contains_required_directive(self):
        for mode in ("grammar", "combinations"):
            rows = MODULE.generate(9, 20, mode)
            self.assertTrue(all(row.rule.startswith("SecRule ") for row in rows))
            self.assertTrue(all(row.mode == mode for row in rows))
        self.assertEqual(20, len(MODULE.generate(9, 20, "mutations")))

    def test_combinations_systematically_exercise_catalogs(self):
        rows = MODULE.generate(7, 6 * 5 * 5 * 2, "combinations")
        rules = [row.rule for row in rows]
        self.assertEqual(len(rules), len(set(rules)))
        self.assertTrue(all("t:" in rule for rule in rules))
        self.assertEqual(set(MODULE.VARIABLES), {rule.split()[1] for rule in rules})
        self.assertTrue(all(any(op in rule for op, _ in MODULE.OPERATORS) for rule in rules))
        for transform in MODULE.TRANSFORMATIONS:
            action = "t:none" if transform == "none" else f"t:{transform}"
            self.assertTrue(any(action in rule for rule in rules))

    def test_seclang_batch_ids_are_unique(self):
        rules = [row.rule for row in MODULE.generate(42, 100, "grammar")]
        ids = [int(value) for rule in rules for value in re.findall(r"(?:^|,)id:(\d+)", rule)]
        self.assertEqual(100, len(ids))
        self.assertEqual(len(ids), len(set(ids)))

    def test_cli_jsonl(self):
        result = subprocess.run([sys.executable, str(SCRIPT), "--seed", "4", "--count", "2"], check=True, text=True, capture_output=True)
        self.assertEqual(2, len(result.stdout.splitlines()))
        self.assertIn('"rule": "SecRule ', result.stdout)

    def test_negative_count_rejected(self):
        result = subprocess.run([sys.executable, str(SCRIPT), "--seed", "4", "--count", "-1"], text=True, capture_output=True)
        self.assertNotEqual(0, result.returncode)


if __name__ == "__main__":
    unittest.main()
