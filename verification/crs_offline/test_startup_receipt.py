import copy
import json
from pathlib import Path
import tempfile
import unittest
from startup_receipt import build
from profile import RULES

class StartupReceiptTests(unittest.TestCase):
    def baseline(self):
        paths = ["/tmp/profile.conf", "/opt/modsecurity-3.0.17/modsecurity.conf-recommended",
                 "/opt/owasp-crs-4.31.0/crs-setup.conf.example"]
        paths += [f"/opt/owasp-crs-4.31.0/rules/{name}" for name in RULES]
        rows = [dict(path=path, role="configuration", sha256=f"{i:064x}", size=1)
                for i, path in enumerate(paths)]
        settings = {"rule_engine_mode":"1", "request_body_access":"1", "response_body_access":"1",
                    "request_body_limit":"13107200", "request_body_no_files_limit":"131072",
                    "response_body_limit":"524288", "json_depth_limit":"512", "arguments_limit":"1000",
                    "pcre_match_limit":"1000"}
        tx = {"crs_setup_version":"34333130", "blocking_paranoia_level":"31",
              "detection_paranoia_level":"31", "inbound_anomaly_score_threshold":"35",
              "outbound_anomaly_score_threshold":"34", "sampling_percentage":"313030",
              "inbound_anomaly_score":None, "outbound_anomaly_score":None}
        readbacks = {"status":"observed", "configuration":settings, "tx_hex":[tx]}
        return {"sources_before":rows,"source_snapshot_unchanged":True,"profile_scope":"recommended-plus-crs",
                "rust_read_receipts":{"status":"observed","paths":paths,"errors":[]},
                "clients":{"rust":{"effective_readbacks":copy.deepcopy(readbacks)},"native":{"effective_readbacks":copy.deepcopy(readbacks)}},"source_sha":"1"*40}
    def native_output(self, report):
        config = report["clients"]["native"]["effective_readbacks"]["configuration"]
        return "LOAD\t861\t\n" + "".join(f"CONFIG\t{k}\t{v}\n" for k, v in config.items())
    def test_known_answer_reconciles_without_claiming_native_reads(self):
        with tempfile.TemporaryDirectory() as td:
            report=self.baseline()
            Path(td, "native.stdout").write_text(self.native_output(report))
            result=build(report,Path(td))
            self.assertEqual(result["status"],"observed")
            self.assertEqual(result["native_loader"]["load_record"]["return_count"],861)
            self.assertIn("no per-file read telemetry",result["native_loader"]["read_receipts"])
            self.assertTrue(result["reconciliation"]["finite_readback_set_equal"])
    def test_negative_incomplete_graph_and_load_diagnostic_are_held(self):
        with tempfile.TemporaryDirectory() as td:
            report=self.baseline(); report["sources_before"].pop(0)
            report["rust_read_receipts"]["paths"].pop(0)
            Path(td, "native.stdout").write_text("CONFIG\trule_engine_mode\t1\n")
            result=build(report,Path(td))
            self.assertEqual(result["status"],"held")
            self.assertTrue(any("27 rule" in e for e in result["failures"]))
            self.assertTrue(any("LOAD diagnostic" in e for e in result["failures"]))
    def test_configuration_and_tx_mismatch_fail_closed(self):
        for field in ("configuration", "tx_hex"):
            with self.subTest(field=field), tempfile.TemporaryDirectory() as td:
                report=self.baseline()
                report["clients"]["rust"]["effective_readbacks"][field][0 if field == "tx_hex" else "rule_engine_mode"] = ({} if field == "tx_hex" else "0")
                Path(td, "native.stdout").write_text(self.native_output(report))
                result=build(report,Path(td))
                self.assertEqual(result["status"],"held")
                self.assertFalse(result["reconciliation"]["finite_readback_set_equal"])
    def test_missing_native_config_row_and_wrong_ordered_reads_are_held(self):
        with tempfile.TemporaryDirectory() as td:
            report=self.baseline()
            report["rust_read_receipts"]["paths"][3], report["rust_read_receipts"]["paths"][4] = report["rust_read_receipts"]["paths"][4], report["rust_read_receipts"]["paths"][3]
            output=self.native_output(report).replace("CONFIG\trequest_body_limit\t13107200\n", "")
            Path(td, "native.stdout").write_text(output)
            result=build(report,Path(td))
            self.assertEqual(result["status"],"held")
            self.assertTrue(any("nine required settings" in e for e in result["failures"]))
            self.assertTrue(any("ordered configuration reads" in e for e in result["failures"]))

if __name__ == "__main__": unittest.main()
