import json
from pathlib import Path
import tempfile
import unittest
from startup_receipt import build

class StartupReceiptTests(unittest.TestCase):
    def baseline(self):
        rows = [dict(path=f"/opt/owasp-crs-4.31.0/rules/rule-{i:02}.conf", role="configuration", sha256=f"{i:064x}", size=1) for i in range(27)]
        rows += [dict(path="/opt/owasp-crs-4.31.0/crs-setup.conf.example", role="configuration", sha256="a"*64, size=1),
                 dict(path="/opt/modsecurity-3.0.17/modsecurity.conf-recommended", role="configuration", sha256="b"*64, size=1)]
        settings = {"engine": "1"}
        readbacks = {"status":"observed", "configuration":settings, "tx_hex":[{}]}
        return {"sources_before":rows,"source_snapshot_unchanged":True,"profile_scope":"recommended-plus-crs",
                "rust_read_receipts":{"status":"observed","paths":[r['path'] for r in rows],"errors":[]},
                "clients":{"rust":{"effective_readbacks":readbacks},"native":{"effective_readbacks":readbacks}},"source_sha":"1"*40}
    def test_known_answer_reconciles_without_claiming_native_reads(self):
        with tempfile.TemporaryDirectory() as td:
            Path(td, "native.stdout").write_text("LOAD\t861\t\nCONFIG\trule_engine_mode\t1\n")
            result=build(self.baseline(),Path(td))
            self.assertEqual(result["status"],"observed")
            self.assertEqual(result["native_loader"]["load_record"]["return_count"],861)
            self.assertIn("no per-file read telemetry",result["native_loader"]["read_receipts"])
            self.assertTrue(result["reconciliation"]["finite_readback_set_equal"])
    def test_negative_incomplete_graph_and_load_diagnostic_are_held(self):
        with tempfile.TemporaryDirectory() as td:
            Path(td, "native.stdout").write_text("CONFIG\trule_engine_mode\t1\n")
            report=self.baseline(); report["sources_before"].pop(0)
            result=build(report,Path(td))
            self.assertEqual(result["status"],"held")
            self.assertTrue(any("27 rule" in e for e in result["failures"]))
            self.assertTrue(any("LOAD diagnostic" in e for e in result["failures"]))

if __name__ == "__main__": unittest.main()
