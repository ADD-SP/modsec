"""Tiny adapter contract tests; no upstream corpus or reference binary is read."""
import importlib.util
import pathlib
import unittest

PATH = pathlib.Path(__file__).with_name("run_reference.py")
spec = importlib.util.spec_from_file_location("run_reference", PATH)
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)

class ReportTests(unittest.TestCase):
    def test_identity_reordering_unsupported_and_raw(self):
        cases = [{"type": "op", "name": "A", "ret": True},
                 {"type": "op", "name": "B", "ret": False},
                 {"type": "other", "name": "U"}]
        results = iter(["NO_MATCH\t", "MATCH\t"])
        rows = runner.replay_cases([("mock", cases, "operators")], lambda _: "\n".join(results))
        self.assertEqual([r["name"] for r in rows], ["A", "B", "U"])
        self.assertEqual([r["status"] for r in rows], ["fail", "fail", "unsupported-type"])
        self.assertEqual(rows[0]["raw_observation"], "NO_MATCH\t")

    def test_expectations_independent_and_errors_not_run(self):
        cases = [{"type": "op", "name": "missing"}, {"type": "op", "name": "unknown", "ret": None}]
        rows = runner.replay_cases([("mock", cases, "operators")], lambda _: "MATCH\tx\nERROR\tunknown operator")
        self.assertEqual([r["status"] for r in rows], ["missing-expectation", "unreliable-not-run"])
        self.assertEqual(rows[1]["expectation_state"], "indeterminate")
        self.assertEqual(rows[1]["raw_observation"], "ERROR\tunknown operator")

    def test_startup_missing_surplus_and_malformed(self):
        case = [{"type": "op", "name": "A", "ret": True}]
        for invoke, expected in [(lambda _: (_ for _ in ()).throw(OSError("launch")), "unreliable-not-run"),
                                 (lambda _: "", "unreliable-not-run"),
                                 (lambda _: "MATCH\tx\nEXTRA\tx", "unreliable-not-run"),
                                 (lambda _: "broken", "unreliable-not-run")]:
            self.assertEqual(runner.replay_cases([("mock", case, "operators")], invoke)[0]["status"], expected)

if __name__ == "__main__": unittest.main()
