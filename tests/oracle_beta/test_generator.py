import importlib.util
import sys
import json
import subprocess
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

    def test_targets_have_matching_synthetic_values(self):
        seen = set()
        for case in generator.generate(51, 500):
            target = case.rule.split()[1]
            if target == "ARGS:q":
                key, expected = "ARGS", case.transaction.get("ARGS", {}).get("q")
            elif target == "ARGS_NAMES":
                key, names = "ARGS_NAMES", case.transaction.get("ARGS_NAMES")
                self.assertIsInstance(names, list)
                self.assertIn("q", names)
                expected = "q"
            elif target == "REQUEST_HEADERS:X-Test":
                key, expected = "REQUEST_HEADERS", case.transaction.get("REQUEST_HEADERS", {}).get("X-Test")
            else:
                key, expected = target, case.transaction.get(target)
            self.assertIn(key, case.transaction, target)
            operand = case.rule.split('"')[1].split(maxsplit=1)[1]
            # Compare against the value after the generated transformation.
            transform = case.features[2]
            transformed = expected.lower() if transform == "lowercase" else expected
            self.assertEqual(operand, transformed, case.rule)
            seen.add(target)
        self.assertEqual(seen, {"REQUEST_METHOD", "REQUEST_URI", "QUERY_STRING", "ARGS:q", "ARGS_NAMES", "REQUEST_HEADERS:X-Test"})

    def test_target_is_selected_with_its_collection_member(self):
        # Regression for independently selected targets/values: every emitted
        # selector must resolve through the fixture's actual data model.
        for case in generator.generate(1, 2_000):
            target = case.rule.split()[1]
            if target == "ARGS:q":
                actual = case.transaction["ARGS"]["q"]
            elif target == "ARGS_NAMES":
                actual = case.transaction["ARGS_NAMES"]
                self.assertEqual(actual, ["q"])
            elif target == "REQUEST_HEADERS:X-Test":
                actual = case.transaction["REQUEST_HEADERS"]["X-Test"]
            else:
                actual = case.transaction[target]

            # The target member is chosen as the operand source. In particular,
            # collection selectors are not treated as unrelated scalar keys.
            if isinstance(actual, list):
                self.assertIn("q", actual)
                actual = "q"
            expected = actual.lower() if case.features[2] == "lowercase" else actual
            operand = case.rule.split('"')[1].split(maxsplit=1)[1]
            self.assertEqual(operand, expected, case.rule)
            self.assertNotIn("ARGS_NAMES:q", case.rule)
            self.assertNotIn("REQUEST_METHOD /local", case.rule)

    def test_cli_jsonl_and_rules_and_invalid_count(self):
        command = [sys.executable, str(MODULE), "--seed", "3", "--count", "2"]
        result = subprocess.run(command, capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        records = [json.loads(line) for line in result.stdout.splitlines()]
        self.assertEqual(len(records), 2)
        rules = subprocess.run(command + ["--format", "rules"], capture_output=True, text=True, check=False)
        self.assertEqual(rules.returncode, 0)
        self.assertEqual(len(rules.stdout.splitlines()), 2)
        invalid = subprocess.run([sys.executable, str(MODULE), "--seed", "3", "--count=-1"], capture_output=True, text=True, check=False)
        self.assertEqual(invalid.returncode, 2)
        self.assertIn("non-negative", invalid.stderr)


if __name__ == "__main__":
    unittest.main()
