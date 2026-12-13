import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

MODULE = Path(__file__).parents[1] / "report.py"
spec = importlib.util.spec_from_file_location("coverage_report", MODULE)
reporter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reporter)


def file_entry(name, counts):
    return {"filename": name, "segments": [[line, 1, count, True, True] for line, count in enumerate(counts, 1)]}


class ReportTests(unittest.TestCase):
    def test_aggregates_scopes_and_keeps_empty_unavailable(self):
        fixture = {"data": [{"files": [
            { "filename": "/repo/crates/engine/src/engine.rs", "segments": [[1, 1, 0, True, True], [1, 5, 1, True, True], [2, 1, 0, True, True]] },
            file_entry("/repo/crates/parser/src/parser.rs", [2]),
            file_entry("/repo/tools/verify/src/main.rs", [0, 0]),
            file_entry("/repo/crates/ffi/src/lib.rs", [1]),
            file_entry("/repo/unknown/src/lib.rs", [1]),
        ]}]}
        result = reporter.report(fixture)
        scopes = result["scopes"]
        self.assertEqual(scopes["core_rule_engine"]["percentage"], 50)
        self.assertEqual(scopes["lexer_parser"]["percentage"], 100)
        self.assertEqual(scopes["verification_tools"]["percentage"], 0)
        self.assertEqual(scopes["operators_transformations_actions"]["status"], "unavailable")
        self.assertEqual(scopes["overall"]["total_lines"], 7)
        self.assertEqual(result["unclassified_sources"], ["/repo/unknown/src/lib.rs"])

    def test_detects_sources_missing_from_export(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "present.rs").write_text("")
            (root / "missing.rs").write_text("")
            result = reporter.report({"data": [{"files": [file_entry(str(root / "present.rs"), [1])]}]}, root)
            self.assertEqual(result["missing_sources"], [str(root / "missing.rs")])

    def test_classification_requires_exact_path_component(self):
        self.assertEqual(reporter.classify("/repo/crates/score_engineering/src/my_actionable.rs"), set())
        self.assertEqual(reporter.classify("/repo/crates/operator/src/action.rs"),
                         {"operators_transformations_actions"})

    def test_explicit_mapping_rejects_overlapping_scope_paths(self):
        fixture = {"data": [{"files": [file_entry(
            "/repo/crates/engine/vendor/crates/parser/src/lib.rs", [1]
        )]}]}
        with self.assertRaisesRegex(ValueError, "multiple explicit scopes"):
            reporter.report(fixture)

    def test_duplicate_canonical_path_across_bundles_fails_closed(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            canonical = root / "crates" / "engine" / "src" / "lib.rs"
            alias = root / "crates" / "engine" / "src" / "nested" / ".." / "lib.rs"
            fixture = {"data": [
                {"files": [file_entry(str(canonical), [1])]},
                {"files": [file_entry(str(alias), [1, 0])]},
            ]}
            with self.assertRaisesRegex(ValueError, "duplicate canonical source path"):
                reporter.report(fixture)

    def test_malformed_llvm_export_fails_closed(self):
        for fixture in ({}, {"data": [{}]}, {"data": [{"files": [{"filename": "x.rs"}]}]}):
            with self.subTest(fixture=fixture), self.assertRaises(ValueError):
                reporter.report(fixture)

    def test_duplicate_paths_with_distinct_real_files_are_not_confused(self):
        fixture = {"data": [
            {"files": [file_entry("/repo/crates/engine/src/a.rs", [1])]},
            {"files": [file_entry("/repo/crates/parser/src/a.rs", [0])]},
        ]}
        result = reporter.report(fixture)
        self.assertEqual(result["scopes"]["overall"]["total_lines"], 2)

    def test_source_root_resolves_relative_export_paths(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / "crates" / "engine.rs"
            source.parent.mkdir()
            source.write_text("fn main() {}\n")
            export = {"data": [{"files": [file_entry("crates/engine.rs", [1])]}]}
            result = reporter.report(export, root)
            self.assertEqual(result["missing_sources"], [])

    def test_real_cargo_llvm_cov_export_line_summary(self):
        fixture = Path(__file__).parent / "fixtures" / "cargo_llvm_cov_export.json"
        document = json.loads(fixture.read_text())
        exported = document["data"][0]
        # Recorded with cargo-llvm-cov 0.9.2; cross-check the reporter's line
        # totals against LLVM's own summary, not region totals.
        lines = exported["totals"]["lines"]
        result = reporter.report(document)["scopes"]["overall"]
        self.assertEqual(result["total_lines"], lines["count"])
        self.assertEqual(result["covered_lines"], lines["covered"])


if __name__ == "__main__":
    unittest.main()
