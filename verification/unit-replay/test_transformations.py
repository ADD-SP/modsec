"""Known-answer checks for fixture escape decoding and exact transformation bytes."""
import hashlib
import importlib.util
import subprocess
import unittest
import tempfile
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
import sys
sys.path.insert(0, str(Path(__file__).resolve().parent))
SPEC = importlib.util.spec_from_file_location("replay_transformations", Path(__file__).with_name("replay_transformations.py"))
replay = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(replay)

class TransformationByteKAT(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.binary = subprocess.run(["cargo", "build", "--locked", "--quiet", "-p", "modsec-unit-replay"], cwd=ROOT, check=True)

    def apply(self, name, value):
        raw = subprocess.run([str(ROOT / "target/debug/modsec-unit-replay")], input=f"transform-{name}\t{value.hex()}\n".encode(), cwd=ROOT, capture_output=True, check=True).stdout
        return bytes.fromhex(raw.decode().strip())

    def test_escaped_nul_hexencode_and_negative_control(self):
        self.assertEqual(replay.byte_string(r"\u0000"), b"\0")
        self.assertEqual(self.apply("hexEncode", replay.byte_string(r"\u0000")), b"00")
        self.assertNotEqual(self.apply("hexEncode", replay.byte_string(r"\u0000")), b"5c7530303030")

    def test_binary_sha1_and_negative_control(self):
        binary = replay.byte_string(r"\x80\x00A")
        observed = self.apply("sha1", binary)
        self.assertEqual(observed, hashlib.sha1(binary).digest())
        self.assertNotEqual(observed, hashlib.sha1(r"\x80\x00A".encode()).digest())

    def test_directional_trim_dispatch_and_negative_controls(self):
        padded = b"  pear  "
        self.assertEqual(self.apply("trimLeft", padded), b"pear  ")
        self.assertEqual(self.apply("trimRight", padded), b"  pear")
        self.assertNotEqual(self.apply("trimLeft", padded), self.apply("trim", padded))
        self.assertNotEqual(self.apply("trimRight", padded), self.apply("trim", padded))
        for name in ("trimLeft", "trimRight"):
            for value in (b" pear", b"pear ", b"", b"pear"):
                self.assertIsInstance(self.apply(name, value), bytes)
        self.assertEqual(self.apply("trimLeft", b" pear"), b"pear")
        self.assertEqual(self.apply("trimRight", b"pear "), b"pear")
        self.assertEqual(self.apply("trimLeft", b"pear "), b"pear ")
        self.assertEqual(self.apply("trimRight", b" pear"), b" pear")
        self.assertEqual(self.apply("trimLeft", b"trim-unavailable-sibling"), b"trim-unavailable-sibling")
        unsupported = subprocess.run([str(ROOT / "target/debug/modsec-unit-replay")], input=b"transform-trimSideways\t70656172\n", cwd=ROOT, capture_output=True, check=True).stdout
        self.assertEqual(unsupported, b"unsupported_transformation\n")

    def test_merged_transforms_use_exact_byte_dispatch(self):
        self.assertEqual(self.apply("base64DecodeExt", b"pear"), bytes.fromhex("a5e6ab"))
        self.assertEqual(self.apply("base64DecodeExt", b"cGVhcg=="), b"pear")
        self.assertEqual(self.apply("base64DecodeExt", b"cGVhcg"), b"pear")
        self.assertEqual(self.apply("base64DecodeExt", b""), b"")
        self.assertEqual(self.apply("base64DecodeExt", b"%%%"), b"")
        self.assertEqual(self.apply("base64DecodeExt", b"\xff\x00\xfe"), b"")
        self.assertEqual(self.apply("base64DecodeExt", b"YXBwbGU="), b"apple")
        self.assertEqual(self.apply("removeComments", b"pear/* plum */apple"), b"pearapple")
        self.assertEqual(self.apply("removeComments", b"pear"), b"pear")
        self.assertEqual(self.apply("removeComments", b"pear\x00apple"), b"pear\x00apple")
        raw = subprocess.run([str(ROOT / "target/debug/modsec-unit-replay")], input=b"transform-unrecognized\t70656172\n", cwd=ROOT, capture_output=True, check=True).stdout
        self.assertEqual(raw, b"unsupported_transformation\n")

    def test_uppercase_replace_nulls_and_identity_replay_kats(self):
        cases = [
            ("uppercase", b"aPpLe pear", b"APPLE PEAR"),
            ("uppercase", b"", b""),
            # The fixture format is JSON text, not a latin-1 byte container.
            # Use a real Unicode scalar so byte_string() emits exactly C3 A9.
            ("uppercase", "Fuji-é".encode("utf-8"), "FUJI-é".encode("utf-8")),
            ("replaceNulls", b"apple\0pear", b"apple pear"),
            ("replaceNulls", b"\0", b" "),
            ("replaceNulls", b"", b""),
            ("none", b"apple\0pear", b"apple\0pear"),
        ]
        for ordinal, (name, source, expected) in enumerate(cases, 1):
            input_text = source.decode("utf-8")
            expected_text = expected.decode("utf-8")
            row = replay.replay_entry(
                {"source": "hand-kat.json", "ordinal": ordinal,
                 "case": {"name": name, "input": input_text,
                          "output": expected_text}},
                lambda request: (lambda process: {
                    "stdout": process.stdout, "stderr": process.stderr,
                    "returncode": process.returncode,
                })(subprocess.run(
                    [str(ROOT / "target/debug/modsec-unit-replay")], cwd=ROOT,
                    input=request, capture_output=True)),
            )
            self.assertEqual(row["assertion"], "pass", row)
            self.assertEqual(row["expected_output_length"], len(row["expected_output_hex"]) // 2)
            self.assertEqual(row["actual_output_length"], len(row["actual_output_hex"]) // 2)
            self.assertEqual(row["execution_state"], "observed")
            self.assertEqual(row["actual_identity"], expected == source)
            self.assertEqual(bytes.fromhex(row["input_hex"]), source)
            self.assertEqual(bytes.fromhex(row["expected_output_hex"]), expected)
            self.assertEqual(bytes.fromhex(row["actual_output_hex"]), expected)
            self.assertEqual(row["input_length"], len(source))
            self.assertEqual(row["actual_output_length"], len(expected))

    def test_transform_mapping_and_unavailable_are_not_execution(self):
        self.assertTrue({"uppercase", "replaceNulls"} <= replay.SUPPORTED)
        row = replay.replay_entry(
            {"source": "hand-kat.json", "ordinal": 8,
             "case": {"name": "notAnExistingTransform", "input": "pear", "output": "pear"}},
            lambda _request: self.fail("unsupported transformation must not execute"),
        )
        self.assertEqual(row["adapter_error"], "unsupported_transformation")
        self.assertEqual(row["execution_state"], "not_executed")
        self.assertIsNone(row["actual_identity"])
        self.assertEqual(row["expected_output_state"], "assertable")


    def test_indeterminate_fixture_escape_is_not_guessed(self):
        self.assertTrue(replay.has_indeterminate(r"\xG1"))
        self.assertEqual(replay.upstream_json2bin(r"\xG1"), r"\xG1")

    def test_transport_records_are_terminal_and_strict(self):
        self.assertEqual(replay.parse_adapter_output(b"70656172\n"), (b"pear", None))
        self.assertEqual(replay.parse_adapter_output(b"70656172\n", 2), (None, "adapter_process_error"))
        self.assertEqual(replay.parse_adapter_output(b"70656172"), (None, "malformed_or_truncated_adapter_output"))
        self.assertEqual(replay.parse_adapter_output(b"70656172\nextra\n"), (None, "malformed_or_truncated_adapter_output"))
        self.assertEqual(replay.parse_adapter_output(b"zz\n"), (None, "malformed_adapter_output"))

    def test_expected_output_states_are_not_collapsed(self):
        # A fixture without output is not asserted; malformed and ambiguous
        # expectations remain distinct and retain their source value.
        self.assertEqual(replay.decode_expected({}), ("not_asserted", None))
        self.assertEqual(replay.decode_expected({"output": 7}), ("invalid_expected_output", None))
        self.assertEqual(replay.decode_expected({"output": r"\xG1"}), ("indeterminate_expected_output", None))
        self.assertEqual(replay.decode_expected({"output": r"ordinary\x41"}), ("assertable", b"ordinaryA"))

    def test_integration_failure_and_framing_rows_keep_identity_and_raw_expectation(self):
        base = {"source": "synthetic.json", "ordinal": 12,
                "case": {"name": "hexEncode", "input": "pear", "output": "expected"}}
        for response, code, error in ((b"4142", 0, "malformed_or_truncated_adapter_output"),
                                      (b"4142\n", 9, "adapter_process_error")):
            with self.subTest(error=error):
                row = replay.replay_entry(base, lambda _request: (response, code))
                self.assertEqual(row["id"], "transformations:synthetic.json#12")
                self.assertEqual(row["source_case"], base["case"])
                self.assertEqual(row["expected_output_raw"], "expected")
                self.assertEqual(row["assertion"], "indeterminate_observation")
                self.assertEqual(row["adapter_error"], error)
                self.assertIsNone(row["actual_output_hex"])

    def test_dispatched_operator_producer_fruit_byte_kat(self):
        """Exercise replay.main -> real Rust operator adapter, not just input helper."""
        import base64
        import hashlib
        import json
        import sys
        import replay as producer
        cases = [
            ("literal_param_escape", "apple", r"\x61pple", 0),
            ("converted_input_escape", r"\x61pple", "apple", 1),
            ("plain_positive", "apple", "apple", 1),
            ("plain_negative", "pear", "apple", 0),
            ("empty_input", "", "apple", 0),
            ("empty_param", "apple", "", 1),
        ]
        with tempfile.TemporaryDirectory() as directory:
            inventory = Path(directory) / "synthetic.jsonl"
            fixture = Path(directory) / "fruit-kat.json"
            output = Path(directory) / "results.jsonl"
            source = "operators/fruit-kat.json"
            source_bytes = json.dumps({"cases": [
                {"name": "contains", "input": inp, "param": param, "ret": expected}
                for _, inp, param, expected in cases
            ]}, separators=(",", ":")).encode()
            fixture.write_bytes(source_bytes)
            snapshot = Path(directory) / "snapshot.json"
            record = {"category": "operators", "source": source,
                      "sha256": hashlib.sha256(source_bytes).hexdigest(),
                      "bytes_base64": base64.b64encode(source_bytes).decode("ascii")}
            snapshot.write_text(json.dumps({"sources": [record]}), encoding="utf-8")
            inventory.write_text("".join(json.dumps({
                "category": "operators", "source": source, "ordinal": i - 1,
                "case": {"name": "contains", "input": inp, "param": param, "ret": expected},
            }) + "\n" for i, (_, inp, param, expected) in enumerate(cases, 1)))
            with mock.patch.object(producer, "INVENTORY", inventory), \
                 mock.patch.object(sys, "argv", ["replay.py", "--output", str(output), "--mode", "batch",
                                                   "--source-snapshot", str(snapshot)]):
                producer.main()
            rows = [json.loads(line) for line in output.read_text().splitlines()]
        self.assertEqual([row["id"] for row in rows],
                         [f"operators:{source}#{i}" for i in range(6)])
        self.assertTrue(all(row["source_sha256"] == record["sha256"] for row in rows))
        for row, (name, _inp, _param, expected) in zip(rows, cases):
            with self.subTest(case=name):
                self.assertEqual(row["expected"], bool(expected))
                self.assertEqual(row["observation"], bool(expected))
                self.assertEqual(row["assertion"], "pass")
                self.assertIsNone(row["adapter_error"])
        # Wrong and absent snapshots must not bypass source authentication or run the adapter.
        for records, error in (([dict(record, sha256="0" * 64)],
                                "source_snapshot_unavailable: changed_or_invalid_evidence"),
                               ([], "source_snapshot_unavailable: missing_or_ambiguous_source")):
            with tempfile.TemporaryDirectory() as directory:
                bad_snapshot, bad_output = Path(directory) / "snapshot.json", Path(directory) / "out.jsonl"
                bad_inventory = Path(directory) / "inventory.jsonl"
                bad_inventory.write_text("".join(json.dumps({
                    "category": "operators", "source": source, "ordinal": i - 1,
                    "case": {"name": "contains", "input": inp, "param": param, "ret": expected},
                }) + "\n" for i, (_, inp, param, expected) in enumerate(cases, 1)), encoding="utf-8")
                bad_snapshot.write_text(json.dumps({"sources": records}), encoding="utf-8")
                with mock.patch.object(producer, "INVENTORY", bad_inventory), \
                     mock.patch.object(sys, "argv", ["replay.py", "--output", str(bad_output), "--mode", "batch",
                                                       "--source-snapshot", str(bad_snapshot)]):
                    producer.main()
                bad_rows = [json.loads(line) for line in bad_output.read_text().splitlines()]
                self.assertTrue(all(row["observation"] is None and row["adapter_error"] == error
                                    for row in bad_rows))
                self.assertTrue(all(row["source_sha256"] is None for row in bad_rows))

    def test_results_writer_creates_missing_directory_and_keeps_counts(self):
        rows = [
            replay.replay_entry({"source": "x", "ordinal": 1, "case": {"name": "hexEncode", "input": "pear", "output": "70656172"}}, lambda _: (b"70656172\n", 0)),
            replay.replay_entry({"source": "x", "ordinal": 2, "case": {"name": "hexEncode", "input": "pear", "output": "70656172"}}, lambda _: (b"bad\n", 0)),
        ]
        self.assertEqual([r["assertion"] for r in rows], ["fail", "indeterminate_observation"])
        self.assertEqual([r["id"] for r in rows], ["transformations:x#1", "transformations:x#2"])
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "missing" / "results.jsonl"
            replay.write_results(rows, path)
            loaded = [__import__("json").loads(line) for line in path.read_text().splitlines()]
        self.assertEqual(len(loaded), 2)
        self.assertEqual([r["assertion"] for r in loaded], ["fail", "indeterminate_observation"])

    def test_terminal_launch_timeout_and_success_rows_keep_raw_evidence(self):
        import base64
        import subprocess
        base = {"source": "mock.json", "ordinal": 7,
                "case": {"name": "hexEncode", "input": "pear", "output": "pear"}}
        outcomes = [
            ({"stdout": b"", "stderr": b"missing", "returncode": None, "failure": "adapter_launch_error"}, "adapter_launch_error", "indeterminate_observation"),
            ({"stdout": b"partial", "stderr": b"hung", "returncode": None, "failure": "adapter_timeout"}, "adapter_timeout", "indeterminate_observation"),
            ({"stdout": b"70656172\n", "stderr": b"warning", "returncode": 0}, None, "pass"),
            ({"stdout": b"partial", "stderr": b"boom", "returncode": 9}, "adapter_process_error", "indeterminate_observation"),
        ]
        for result, error, verdict in outcomes:
            with self.subTest(error=error):
                row = replay.replay_entry(base, lambda _request: result)
                self.assertEqual(row["id"], "transformations:mock.json#7")
                self.assertEqual(row["adapter_error"], error)
                self.assertEqual(row["assertion"], verdict)
                self.assertEqual(base64.b64decode(row["adapter_stdout_base64"]), result["stdout"])
                self.assertEqual(base64.b64decode(row["adapter_stderr_base64"]), result["stderr"])

    def test_launch_oserror_is_converted_and_following_case_continues(self):
        base = {"source": "mock.json", "ordinal": 8,
                "case": {"name": "hexEncode", "input": "pear"}}
        with unittest.mock.patch.object(replay.subprocess, "run", side_effect=PermissionError("EACCES: denied")):
            failed = replay.replay_entry(base, replay.run_adapter)
        self.assertEqual(failed["id"], "transformations:mock.json#8")
        self.assertEqual(failed["adapter_error"], "adapter_launch_error")
        self.assertIn(b"EACCES", __import__("base64").b64decode(failed["adapter_stderr_base64"]))
        good = dict(base, ordinal=9)
        row = replay.replay_entry(good, lambda _request: {"stdout": b"70656172\n", "stderr": b"", "returncode": 0})
        self.assertEqual(row["id"], "transformations:mock.json#9")
        self.assertIsNone(row["adapter_error"])

    def test_real_transformation_producer_fruit_byte_known_answers(self):
        """Exercise replay_entry -> real Rust transformation adapter."""
        cases = [("lowercase", "APPLE", "apple"), ("lowercase", r"\x41PPLE", "apple"), ("none", "pear", "pear"),
                 ("hexEncode", "plum", "706c756d"), ("lowercase", "", "")]
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            fixture = Path(directory) / "immutable.json"
            fixture.write_bytes(b"synthetic immutable lowercase KAT source\n")
            rel = fixture.relative_to(ROOT).as_posix()
            rows = [replay.replay_entry(
                {"source": "fruit-kat.json", "source_path": rel, "ordinal": i,
                 "case": {"name": name, "input": value, "output": expected}},
                replay.run_adapter) for i, (name, value, expected) in enumerate(cases)]
            self.assertTrue(all(row["source_sha256"] == hashlib.sha256(fixture.read_bytes()).hexdigest() for row in rows))
        self.assertEqual([bytes.fromhex(row["actual_output_hex"]) for row in rows],
                     [b"apple", b"apple", b"pear", b"706c756d", b""])
        for row, (_, value, expected) in zip(rows, cases):
            with self.subTest(input=value):
                self.assertEqual(row["expected_output_raw"], expected)
                self.assertEqual(row["expected_output_hex"], expected.encode().hex())
                self.assertTrue(row["actual_equals_expected"])
                self.assertEqual(row["assertion"], "pass")
                self.assertIsNone(row["adapter_error"])

    def test_absent_and_bad_expectations_retain_actual_and_do_not_collapse(self):
        base = {"source": "missing-source", "ordinal": 1, "case": {"name": "lowercase", "input": "APPLE"}}
        ok = replay.replay_entry(base, lambda _: (b"6170706c65\n", 0))
        self.assertEqual(ok["expected_output_state"], "not_asserted")
        self.assertEqual(ok["actual_output_hex"], b"apple".hex())
        self.assertEqual(ok["assertion"], "not_asserted")
        self.assertIsNone(ok["source_sha256"])
        wrong = replay.replay_entry(dict(base, case={**base["case"], "output": "pear"}), lambda _: (b"6170706c65\n", 0))
        self.assertEqual(wrong["assertion"], "fail")
        self.assertEqual(wrong["actual_output_hex"], b"apple".hex())
        malformed = replay.replay_entry(dict(base, case={**base["case"], "output": 42}), lambda _: (b"6170706c65\n", 0))
        self.assertEqual(malformed["expected_output_state"], "invalid_expected_output")
        self.assertEqual(malformed["actual_output_hex"], b"apple".hex())
        self.assertEqual(replay.parse_adapter_output(b"61 62\n"), (None, "malformed_adapter_output"))

if __name__ == "__main__":
    unittest.main()
