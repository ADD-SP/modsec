"""Synthetic fruit-format producer conversion tests; no fixture or runner access."""
import unittest

from paired_report import paired_report
from producer_conversion import convert_native, convert_rust, discover_source
from test_paired_report import inventory


SOURCE = {"path": "fruit.yaml", "sha256": "a" * 64, "ordinal": 0}


def native(ids):
    lines = ["log_callback\tregistered", "load\t0"]
    for stage, values in enumerate(ids, 1):
        lines.append("request\t0\tintervention=0\tstatus=0")
        lines.extend(f"rule\t{i}\tphase=1" for i in values)
        lines.append(f"stage\t{stage}\tresult=0")
    return "\n".join(lines) + "\n"


def rust(ids):
    lines = ["LOAD\tok\t1"]
    for stage, values in enumerate(ids):
        lines.append(f"STAGE\t{stage}\tHEADERS\tContinue\t")
        lines.append(f"STAGE\t{stage}\tLOGGING\tContinue\taudit=false\t" + ",".join(map(str, values)))
    return "\n".join(lines) + "\n"


class ProducerConversionTests(unittest.TestCase):
    def test_native_and_rust_measured_outputs_join_end_to_end(self):
        # Replace expected source digest with the explicitly discovered binding.
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        discovered = discover_source(inv, "fruit.yaml", 0)
        native_rows = convert_native(native([[41], [42]]), discovered)
        rust_rows = convert_rust(rust([[41], [42]]), discovered)
        report = paired_report(inv, native_rows, rust_rows)
        self.assertEqual([r["actual_ids_comparison"] for r in report["rows"]], ["equal", "equal"])
        self.assertEqual(report["rows"][1]["native"][0]["actual_ordered_ids"], [42])
        self.assertEqual([r["audit_decision"] for r in rust_rows], ["false", "false"])

    def test_actuals_compare_independently_of_failed_assertions(self):
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        for stage in inv["files"][0]["tests"][0]["stages"]:
            stage["expectation"] = {"log": {"expect_ids": [9, 10]}}
        report = paired_report(inv, convert_native(native([[7], [8]]), SOURCE),
                               convert_rust(rust([[7], [6]]), SOURCE))
        self.assertEqual(report["rows"][0]["actual_ids_comparison"], "equal")
        self.assertEqual(report["rows"][1]["actual_ids_comparison"], "different")
        self.assertEqual([p["disposition"] for p in report["rows"][0]["native"][0]["assertions"]], ["failed", "failed"])

    def test_rejects_truncated_or_malformed_native_and_rust_framing(self):
        for transcript in (native([[41]]).rstrip("\n"), "log_callback\tregistered\nload\t0\nstage\tx\tresult=0\n"):
            with self.assertRaises(ValueError):
                convert_native(transcript, SOURCE)
        with self.assertRaises(ValueError):
            convert_rust(rust([[41]]).rstrip("\n"), SOURCE)
        with self.assertRaises(ValueError):
            convert_rust("LOAD\tok\t1\nSTAGE\t0\tLOGGING\tContinue\taudit=no\t41\n", SOURCE)
        good = native([[41]])
        for malformed in ("request\tgarbage", "response\tgarbage"):
            with self.assertRaises(ValueError):
                convert_native(good.replace("request\t0\tintervention=0\tstatus=0", malformed), SOURCE)
        # A fully framed but impossible lifecycle is still malformed.
        with self.assertRaises(ValueError):
            convert_rust("LOAD\tok\t1\nSTAGE\t0\tHEADERS\tContinue\t\n"
                         "STAGE\t0\tRESPONSE_BODY\tContinue\t\n"
                         "STAGE\t0\tBODY\tContinue\t\n"
                         "STAGE\t0\tLOGGING\tContinue\t41\n", SOURCE)
        valid = rust([[41]])
        # Rust stage rows retain empty fields and reject extra columns.
        with self.assertRaises(ValueError):
            convert_rust(valid.replace("HEADERS\tContinue\t\n", "HEADERS\tContinue\t\tgarbage\n"), SOURCE)
        with self.assertRaises(ValueError):
            convert_rust(valid.replace("LOGGING\tContinue\taudit=false\t41\n", "LOGGING\tContinue\taudit=false\t41\textra\n"), SOURCE)
        # LOAD must be the first producer record, before every stage.
        with self.assertRaises(ValueError):
            convert_rust(valid.replace("LOAD\tok\t1\n", "") + "LOAD\tok\t1\n", SOURCE)
        # Unknown records must not be silently discarded beside valid records.
        with self.assertRaises(ValueError):
            convert_rust(rust([[41]]).replace("LOAD\tok\t1\n", "LOAD\tok\t1\nMYSTERY\tok\n"), SOURCE)

    def test_current_and_legacy_logging_shapes_and_actual_chronology(self):
        legacy = "LOAD\tok\t1\nSTAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\t41,41\n"
        row = convert_rust(legacy, SOURCE)[0]
        self.assertEqual(row["actual_ordered_ids"], [41, 41])
        self.assertIsNone(row["audit_decision"])
        # Reordering whole stage groups is not repaired by sorting stage IDs.
        disordered = rust([[41], [42]]).replace(
            "STAGE\t0\tLOGGING\tContinue\taudit=false\t41\nSTAGE\t1\tHEADERS",
            "STAGE\t1\tHEADERS", 1)
        disordered = disordered.replace("STAGE\t1\tLOGGING\tContinue\taudit=false\t42\n", "") + "STAGE\t0\tLOGGING\tContinue\taudit=false\t41\n"
        with self.assertRaises(ValueError):
            convert_rust(disordered, SOURCE)
        for malformed in ("audit=", "audit=unknown", "audit=false"):
            # Current record requires both the decision and its final ID field.
            raw = "LOAD\tok\t1\nSTAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\t" + malformed + "\n"
            with self.assertRaises(ValueError):
                convert_rust(raw, SOURCE)


if __name__ == "__main__":
    unittest.main()
