"""Synthetic fruit-format producer conversion tests; no fixture or runner access."""
import unittest

from paired_report import paired_report
from producer_conversion import convert_native, convert_rust, discover_source
from test_paired_report import inventory


SOURCE = {"path": "fruit.yaml", "sha256": "a" * 64, "ordinal": 0}


def bind_synthetic_load_receipts(rows, inv):
    """Add independently supplied synthetic receipts for consumer integration KATs.

    The text converters deliberately do not invent producer load provenance;
    these test-only records model the explicit receipt a caller must supply.
    """
    stages = inv["files"][0]["tests"][0]["stages"]
    profile = {"logical_profile": "fruit", "sha256": "fruit-profile"}
    for row in rows:
        producer = row["producer"]
        declaration = stages[row["stage_ordinal"]]["load_identity"][producer]
        row["transaction_association"] = {
            "load_instance": declaration["load_instance"],
            "profile_identity": profile,
            "startup_observations": [["ENGINE_STATE", "On"]],
        }
    return rows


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
        lines.append(f"STAGE\t{stage}\tLOGGING\tContinue\t" + ",".join(map(str, values)))
    return "\n".join(lines) + "\n"


class ProducerConversionTests(unittest.TestCase):
    def test_native_and_rust_measured_outputs_join_end_to_end(self):
        # Replace expected source digest with the explicitly discovered binding.
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        discovered = discover_source(inv, "fruit.yaml", 0)
        native_rows = bind_synthetic_load_receipts(convert_native(native([[41], [42]]), discovered), inv)
        rust_rows = bind_synthetic_load_receipts(convert_rust(rust([[41], [42]]), discovered), inv)
        # Conversion establishes transcript framing and source attribution, not
        # a load/transaction association. The consumer must reject it unbound.
        unbound = paired_report(inv, convert_native(native([[41], [42]]), discovered),
                                convert_rust(rust([[41], [42]]), discovered))
        self.assertEqual(unbound["run_status"], "incomplete")
        self.assertEqual([row["actual_ids_comparison"] for row in unbound["rows"]],
                         ["unavailable", "unavailable"])
        report = paired_report(inv, native_rows, rust_rows)
        self.assertEqual([r["actual_ids_comparison"] for r in report["rows"]], ["equal", "equal"])
        self.assertEqual(report["rows"][1]["native"][0]["actual_ordered_ids"], [42])

    def test_actuals_compare_independently_of_failed_assertions(self):
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        for stage in inv["files"][0]["tests"][0]["stages"]:
            stage["expectation"] = {"log": {"expect_ids": [9, 10]}}
        report = paired_report(inv,
                               bind_synthetic_load_receipts(convert_native(native([[7], [8]]), SOURCE), inv),
                               bind_synthetic_load_receipts(convert_rust(rust([[7], [6]]), SOURCE), inv))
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
            convert_rust("LOAD\tok\t1\nSTAGE\t0\tLOGGING\tContinue\t41\n", SOURCE)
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
        # Rust stage layouts are exactly five tab-delimited fields, even when
        # the measured non-logging field is empty.
        with self.assertRaises(ValueError):
            convert_rust(valid.replace("HEADERS\tContinue\t\n", "HEADERS\tContinue\t\tgarbage\n"), SOURCE)
        with self.assertRaises(ValueError):
            convert_rust(valid.replace("LOGGING\tContinue\t41\n", "LOGGING\tContinue\t41\textra\n"), SOURCE)
        # LOAD must be the first producer record, before every stage.
        with self.assertRaises(ValueError):
            convert_rust(valid.replace("LOAD\tok\t1\n", "") + "LOAD\tok\t1\n", SOURCE)
        # Unknown records must not be silently discarded beside valid records.
        with self.assertRaises(ValueError):
            convert_rust(rust([[41]]).replace("LOAD\tok\t1\n", "LOAD\tok\t1\nMYSTERY\tok\n"), SOURCE)


if __name__ == "__main__":
    unittest.main()
