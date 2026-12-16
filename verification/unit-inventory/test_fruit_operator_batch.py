"""Explicit KAT for paired measurements bound to the five-case fruit ledger."""
import copy
import base64
import hashlib
import unittest
from pathlib import Path
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fruit_operator_batch
import paired_report
import extract


class MeasuredFruitBatchKat(unittest.TestCase):
    def test_operator_expectation_does_not_erase_measured_streq(self):
        """Actual discovery, adapter, projection and pairing with canned protocol output."""
        import json
        from unittest.mock import patch

        cases = [
            {"type":"op", "name":"streq", "input":"pear", "param":"pear", "ret":1},
            {"type":"op", "name":"streq", "input":"plum", "param":"pear", "ret":0},
            {"type":"op", "name":"streq", "input":"kiwi", "param":"kiwi"},
            {"type":"op", "name":"streq", "input":"mango", "param":"mango", "ret":"yes"},
        ]
        snapshots = {"operators/fruit-kat.json": json.dumps(cases).encode()}
        batch = fruit_operator_batch.fruit_batch_ledger.discover(snapshots)
        try:
            # Fabricated scalar responses at the component protocol boundary;
            # no Rust executable, reference binary, or external command runs.
            canned = b"".join(
                f"id:operators:operators/fruit-kat.json#{i}\tobserved\t{int(i != 1)}\n".encode()
                for i in range(4))
            rows = fruit_operator_batch._rust_rows(batch["bindings"], canned_output=canned)
            self.assertEqual([r["observation"] for r in rows], [True, False, True, True])
            self.assertEqual([r["assertion"] for r in rows], ["pass", "pass", "unavailable", "unavailable"])
            # Pair through both public reporting layers. Native is an inert
            # scalar canned counterpart; it asserts no real native execution.
            native = copy.deepcopy(rows)
            for row in native:
                row["raw_response_base64"] = row["raw_response_base64"]
            streams = {}
            for side, producer in (("native", paired_report.PRODUCERS["native"]),
                                   ("rust", paired_report.PRODUCERS["rust"])):
                streams[side] = {"side": side, "producer": producer,
                    "source_sha256": "per-row", "rows": native if side == "native" else rows}
            result = paired_report.report(batch["discovery"], streams["native"], streams["rust"])
            self.assertEqual([x["status"] for x in result["comparisons"]], ["compared"] * 4)
            for index in (2, 3):
                row = result["comparisons"][index]["rust"]
                self.assertTrue(row["measurement_valid"])
                self.assertFalse(row["expected_assertion_valid"])
                self.assertEqual(row["operator_comparison"]["expectation_status"], "missing" if index == 2 else "invalid")
        finally:
            batch["_temporary_directory"].cleanup()

    def test_mutated_source_metadata_cannot_pass_through_pair_report(self):
        """The consumer rejects a forged source digest on an otherwise valid row."""
        import json

        cases = [{"type": "op", "name": "streq", "input": "pear",
                  "param": "pear", "ret": 1}]
        batch = fruit_operator_batch.fruit_batch_ledger.discover({
            "operators/fruit-meta.json": json.dumps(cases).encode()})
        try:
            canned = b"id:operators:operators/fruit-meta.json#0\tobserved\t1\n"
            rust_rows = fruit_operator_batch._rust_rows(batch["bindings"], canned_output=canned)
            rust_rows[0]["source_sha256"] = "0" * 64  # synthetic metadata mutation
            native_rows = copy.deepcopy(rust_rows)
            for rows in (native_rows, rust_rows):
                # Preserve a valid counterpart, so only Rust's mutated metadata
                # is responsible for the failed pair.
                rows[0]["source_sha256"] = batch["bindings"][0]["source_sha256"]
            rust_rows[0]["source_sha256"] = "0" * 64
            streams = {
                "native": {"side": "native", "producer": paired_report.PRODUCERS["native"],
                           "source_sha256": "per-row", "rows": native_rows},
                "rust": {"side": "rust", "producer": paired_report.PRODUCERS["rust"],
                         "source_sha256": "per-row", "rows": rust_rows},
            }
            result = paired_report.report(batch["discovery"], streams["native"], streams["rust"])
            comparison = result["comparisons"][0]
            self.assertEqual(comparison["status"], "unavailable")
            self.assertIsNone(comparison["actuals_equal"])
            rust = comparison["rust"]
            self.assertEqual(rust["status"], "unreliable")
            self.assertFalse(rust["measurement_valid"])
            self.assertEqual(result["accounting"]["paired_cases"], 0)
        finally:
            batch["_temporary_directory"].cleanup()

    def test_decoder_to_paired_ledger_rejects_repeated_first_frame(self):
        """Exercise the real frame decoder and final ledger with a synthetic transport."""
        import json
        from types import SimpleNamespace
        from unittest.mock import patch

        snapshots = {"operators/fruit-frames.json": json.dumps([
            {"type": "op", "name": "contains", "input": "pear", "param": "pea", "ret": 1},
            {"type": "op", "name": "contains", "input": "plum", "param": "pea", "ret": 0},
            {"type": "op", "name": "contains", "input": "kiwi", "param": "i", "ret": 0},
        ]).encode()}
        real_run = fruit_operator_batch.subprocess.run
        first_frame = None

        def repeated_first(argv, **kwargs):
            nonlocal first_frame
            if argv and str(argv[0]) == str(fruit_operator_batch.run_reference.BINARY):
                request_lines = kwargs["input"].decode("ascii").splitlines()
                if first_frame is None:
                    fields = request_lines[0].split("\t")
                    request_id = bytes.fromhex(fields[0]).decode("ascii")
                    echoed_input = fields[6]
                    first_frame = f"{request_id}\t{echoed_input}\tMATCH\t\n".encode("ascii")
                # Same valid response is deliberately repeated three times.
                return SimpleNamespace(stdout=first_frame * len(request_lines))
            return real_run(argv, **kwargs)

        with patch.object(fruit_operator_batch.run_reference, "build_runner"), \
             patch.object(fruit_operator_batch.subprocess, "run", side_effect=repeated_first):
            batch = fruit_operator_batch.measure(snapshots)
        try:
            native_rows = batch["native"]["rows"]
            self.assertEqual([row["observation"] for row in native_rows], [None, None, None])
            self.assertEqual([row["assertion"] for row in native_rows], ["unavailable"] * 3)
            self.assertTrue(all(row.get("raw_response_base64") for row in native_rows))
            self.assertEqual([row["status"] for row in batch["report"]["comparisons"]],
                             ["unavailable"] * 3)
            self.assertEqual(batch["report"]["accounting"]["paired_cases"], 0)
        finally:
            batch["_temporary_directory"].cleanup()

    def test_decoder_to_paired_ledger_retains_missing_count_and_truncation(self):
        """Incomplete transport retains batch bytes, ledger rows and good siblings where possible."""
        import json
        from types import SimpleNamespace
        from unittest.mock import patch
        snapshots = {"operators/incomplete.json": json.dumps([
            {"type": "op", "name": "contains", "input": "pear", "param": "pea", "ret": 1},
            {"type": "op", "name": "contains", "input": "plum", "param": "plu", "ret": 1},
        ]).encode()}
        real_run = fruit_operator_batch.subprocess.run
        for mode in ("missing", "truncated"):
            received = []
            def incomplete(argv, **kwargs):
                if argv and str(argv[0]) == str(fruit_operator_batch.run_reference.BINARY):
                    fields = kwargs["input"].decode("ascii").splitlines()[0].split("\t")
                    request_id = bytes.fromhex(fields[0]).decode("ascii")
                    first = f"{request_id}\t{fields[6]}\tMATCH\t\n".encode("ascii")
                    tail = b"" if mode == "missing" else b"partial\xff"
                    received.append(first + tail)
                    return SimpleNamespace(stdout=received[-1])
                return real_run(argv, **kwargs)
            with self.subTest(mode=mode), \
                 patch.object(fruit_operator_batch.run_reference, "build_runner"), \
                 patch.object(fruit_operator_batch.subprocess, "run", side_effect=incomplete):
                batch = fruit_operator_batch.measure(snapshots)
            try:
                rows = batch["native"]["rows"]
                self.assertEqual(len(rows), 2)
                self.assertEqual([row["assertion"] for row in rows], ["pass", "unavailable"])
                self.assertEqual(rows[1]["adapter_error"], "missing or ambiguous response row")
                # The unavailable sibling retains every byte, including a
                # non-ASCII byte in an unterminated tail, not a lossy decode.
                evidence = json.loads(base64.b64decode(
                    rows[1]["raw_response_base64"]).decode("utf-8"))
                self.assertEqual(evidence, {"batch_bytes_hex": received[0].hex()})
                if mode == "truncated":
                    self.assertTrue(evidence["batch_bytes_hex"].endswith("ff"))
                self.assertEqual([row["status"] for row in batch["report"]["comparisons"]], ["compared", "unavailable"])
                self.assertEqual(batch["report"]["accounting"]["paired_cases"], 1)
            finally:
                batch["_temporary_directory"].cleanup()

    def test_native_projection_never_reparses_unreliable_verdicts(self):
        from unittest.mock import patch
        digest = "a" * 64
        bindings = []
        for i, ret in enumerate((1, 0, 1)):
            case = {"type": "op", "name": "contains", "input": f"v{i}", "param": "v", "ret": ret}
            bindings.append({"identity": {"category": "operators", "path": "synthetic.json", "ordinal": i},
                             "source_sha256": digest, "case": case, "input_bytes": case["input"].encode()})
        ledger = {"source_root": "/tmp", "files": [{"path": "synthetic.json", "cases": [
            {"ordinal": i, "case": item["case"]} for i, item in enumerate(bindings)]}]}
        observations = []
        for i, item in enumerate(bindings):
            observations.append({"identity": {"category":"operators", "source":"synthetic.json", "ordinal":i},
                "source_sha256":digest,"case":item["case"],"effective_input_hex":item["input_bytes"].hex(),
                "effective_param_hex":"76", "raw_observation":"wrong-id\\t00\\tMATCH\\t", "judgment":"pass",
                "status":"unreliable-not-run" if i in (1,2) else "fail",
                "error":"response ID/input correlation mismatch" if i in (1,2) else None,
                "operator_observation":False if i == 0 else True})
        with patch.object(fruit_operator_batch.Path, "read_bytes", return_value=b"synthetic"), \
             patch.object(fruit_operator_batch.run_reference, "build_runner"), \
             patch.object(fruit_operator_batch.run_reference, "replay_cases", return_value=observations):
            rows = fruit_operator_batch._native_rows(ledger, bindings)
        self.assertEqual([row["observation"] for row in rows], [False, None, None])
        self.assertEqual(rows[0]["assertion"], "fail")  # measured failure survives
        self.assertEqual([row["assertion"] for row in rows[1:]], ["unavailable", "unavailable"])
        self.assertTrue(all(row["raw_response_base64"] for row in rows[1:]))

    def test_native_projection_keeps_ledger_when_decoder_omits_identity(self):
        from unittest.mock import patch
        digest = "b" * 64
        cases = [{"type": "op", "name": "contains", "input": "apple", "param": "app", "ret": 1},
                 {"type": "op", "name": "contains", "input": "pear", "param": "e", "ret": 1}]
        bindings = [{"identity": {"category": "operators", "path": "fruit.json", "ordinal": i},
                     "source_sha256": digest, "case": case, "input_bytes": case["input"].encode()}
                    for i, case in enumerate(cases)]
        ledger = {"source_root": "/tmp", "files": [{"path": "fruit.json", "cases":
                  [{"ordinal": i, "case": case} for i, case in enumerate(cases)]}]}
        good = {"identity": {"category": "operators", "source": "fruit.json", "ordinal": 0},
                "source_sha256": digest, "case": cases[0], "effective_input_hex": "6170706c65",
                "effective_param_hex": "617070", "status": "pass", "operator_observation": True,
                "raw_observation": "id\t6170706c65\tMATCH\t"}
        with patch.object(fruit_operator_batch.Path, "read_bytes", return_value=b"synthetic"), \
             patch.object(fruit_operator_batch.run_reference, "build_runner"), \
             patch.object(fruit_operator_batch.run_reference, "replay_cases", return_value=[good]):
            rows = fruit_operator_batch._native_rows(ledger, bindings)
        self.assertEqual([row["ordinal"] for row in rows], [0, 1])
        self.assertEqual(rows[0]["assertion"], "pass")
        self.assertEqual(rows[1]["assertion"], "unavailable")
        self.assertIsNone(rows[1]["observation"])
        self.assertIn("omitted requested identity", rows[1]["adapter_error"])

    @classmethod
    def setUpClass(cls):
        cls.batch = fruit_operator_batch.measure()

    @classmethod
    def tearDownClass(cls):
        cls.batch["_temporary_directory"].cleanup()

    def test_real_native_and_rust_component_measurements(self):
        batch = self.batch
        report = batch["report"]
        self.assertEqual(len(batch["native"]["rows"]), 5)
        self.assertEqual(len(batch["rust"]["rows"]), 5)
        self.assertEqual(batch["scope"]["unavailable"], [])
        self.assertEqual(report["accounting"]["declared_cases"], 5)
        self.assertEqual(report["accounting"]["paired_cases"], 5)
        self.assertEqual(report["accounting"]["unavailable_cases"], 0)
        self.assertTrue(all(row["status"] == "compared" for row in report["comparisons"]))
        self.assertTrue(all(row["actuals_equal"] for row in report["comparisons"]))
        self.assertEqual([row["observation"] for row in batch["native"]["rows"][:2]], [True, False])
        self.assertEqual([row["identity"]["ordinal"] for row in batch["bindings"]], [0, 1, 0, 1, 2])

    def test_callable_snapshot_path_discovers_and_measures_multiple_sources(self):
        import json
        snapshots = {
            "operators/fruit-a.json": json.dumps([
                {"type": "op", "name": "contains", "input": "apple", "param": "app", "ret": 1},
                {"type": "op", "name": "futureFruit", "input": "pear", "param": "p", "ret": 1},
            ]).encode(),
            "operators/fruit-b.json": json.dumps([
                {"type": "op", "name": "streq", "input": "pear", "param": "pear", "ret": 1},
            ]).encode(),
            "transformations/fruit-c.json": json.dumps([
                {"type": "tfn", "name": "lowercase", "input": "KiWi", "output": "kiwi"},
                {"type": "tfn", "name": "none", "input": "PlUm", "output": "PlUm"},
            ]).encode(),
        }
        measured = fruit_operator_batch.measure(snapshots)
        try:
            ledger = measured["report"]["accounting"]["declared_case_ledger"]
            self.assertEqual(len(ledger), 5)
            self.assertEqual([row["identity"]["ordinal"] for row in ledger], [0, 1, 0, 0, 1])
            self.assertEqual({row["identity"]["sha256"] for row in ledger},
                             {hashlib.sha256(value).hexdigest() for value in snapshots.values()})
            comparisons = measured["report"]["comparisons"]
            self.assertEqual([item["status"] for item in comparisons],
                             ["compared", "unavailable", "compared", "compared", "compared"])
            self.assertTrue(all(item["actuals_equal"] for item in comparisons
                                if item["status"] == "compared"))
            self.assertEqual(len(measured["source_bytes_base64"]), 3)
        finally:
            measured["_temporary_directory"].cleanup()

    def test_real_transform_producers_keep_unavailable_siblings_and_expectation_states(self):
        import json
        snapshots = {
            "transformations/a.json": json.dumps([
                {"type": "tfn", "name": "lowercase", "input": "ApPlE", "output": "apple"},
                {"type": "tfn", "name": "futureFruitTransform", "input": "PlUm", "output": "plum"},
                {"type": "tfn", "name": "lowercase", "input": "KiWi"},
                {"type": "tfn", "name": "none", "input": "", "output": ""},
                {"type": "tfn", "name": "none", "input": "Pear", "output": "deliberately-wrong"},
            ]).encode(),
            "transformations/b.json": json.dumps([
                {"type": "tfn", "name": "lowercase", "input": "BANANA", "output": "banana"},
            ]).encode(),
        }
        measured = fruit_operator_batch.measure(snapshots)
        try:
            ledger = measured["report"]["accounting"]["declared_case_ledger"]
            self.assertEqual(len(ledger), 6)
            for side in ("native", "rust"):
                rows = measured[side]["rows"]
                self.assertEqual([(row["source"], row["ordinal"]) for row in rows],
                                 [("transformations/a.json", i) for i in range(5)] +
                                 [("transformations/b.json", 0)])
                self.assertEqual(rows[1]["observation_status"],
                                 "observed" if side == "native" else "unsupported_operation")
                self.assertEqual(rows[1]["actual_output_hex"], "506c556d" if side == "native" else None)
                self.assertEqual(rows[1]["observation_reason"],
                                 None if side == "native" else "unsupported_transformation")
                self.assertTrue(rows[1]["raw_observation"])
                self.assertEqual(rows[1]["adapter_error"],
                                 None if side == "native" else "unsupported_transformation")
                self.assertEqual(rows[2]["expected_output_state"], "missing")
                self.assertEqual(rows[2]["assertion"], "not_asserted")
                self.assertEqual(rows[3]["expected_output_state"], "assertable")
                self.assertEqual(rows[3]["actual_output_hex"], "")
                self.assertEqual(rows[4]["assertion"], "fail")
                self.assertEqual(rows[5]["assertion"], "pass")
            for row in measured["report"]["comparisons"]:
                if row["identity"][1:] == ("transformations/a.json", 0):
                    self.assertEqual(row["status"], "compared")
        finally:
            measured["_temporary_directory"].cleanup()

    def test_reordering_preserves_identity_join_not_row_position(self):
        batch = self.batch
        native = copy.deepcopy(batch["native"])
        rust = copy.deepcopy(batch["rust"])
        native["rows"].reverse()
        result = paired_report.report(batch["discovery"], native, rust)
        comparisons = {tuple(row["identity"]): row for row in result["comparisons"]}
        for row in batch["report"]["comparisons"]:
            key = tuple(row["identity"])
            self.assertEqual(comparisons[key]["status"], "compared")
        projected = {(row["identity"]["category"], row["identity"]["path"],
                      row["identity"]["ordinal"]): row for row in result["streams"]["native"]["rows"]
                     if row.get("identity")}
        self.assertEqual(projected[("operators", "operators/fruit.json", 0)]
                         ["operator_comparison"]["observation"], True)
        self.assertEqual(projected[("operators", "operators/fruit.json", 1)]
                         ["operator_comparison"]["observation"], False)

    def test_drop_and_missing_observation_are_not_counted(self):
        batch = self.batch
        native = copy.deepcopy(batch["native"])
        rust = copy.deepcopy(batch["rust"])
        native["rows"].pop(0)
        result = paired_report.report(batch["discovery"], native, rust)
        first = next(row for row in result["comparisons"]
                     if row["identity"] == ("operators", "operators/fruit.json", 0))
        self.assertNotEqual(first["status"], "compared")
        self.assertIsNone(first.get("actuals_equal"))
        self.assertLess(result["accounting"]["paired_cases"], 5)

        native = copy.deepcopy(batch["native"])
        native["rows"].reverse()
        native["rows"].pop()
        dropped_and_reordered = paired_report.report(batch["discovery"], native, batch["rust"])
        first_again = next(row for row in dropped_and_reordered["comparisons"]
                           if row["identity"] == ("operators", "operators/fruit.json", 0))
        self.assertEqual(first_again["status"], "unavailable")
        self.assertIsNone(first_again.get("actuals_equal"))

        rust = copy.deepcopy(batch["rust"])
        rust["producer"] = paired_report.PRODUCERS["rust"]
        rust["source_sha256"] = "per-row"
        rust["rows"] = [copy.deepcopy(batch["native"]["rows"][0])]
        rust["rows"][0]["effective_input_hex"] = b"changed".hex()
        changed = paired_report.report(batch["discovery"], batch["native"], rust)
        changed_input = next(row for row in changed["comparisons"]
                             if row["identity"] == ("operators", "operators/fruit.json", 0))
        self.assertNotEqual(changed_input["status"], "compared")
        self.assertIsNone(changed_input.get("actuals_equal"))

        transform = next(row for row in batch["report"]["comparisons"]
                         if row["identity"] == ("transformations", "transformations/fruit.json", 0))
        self.assertEqual(transform["status"], "compared")

    def test_unrun_producer_keeps_transformations_explicitly_unavailable(self):
        batch = self.batch
        unavailable_rust = {"side": "rust", "producer": None,
                            "source_sha256": None, "rows": [],
                            "availability": "unavailable",
                            "reason": "producer intentionally not invoked in this negative control"}
        report = paired_report.report(batch["discovery"], batch["native"], unavailable_rust)
        transform = next(row for row in report["comparisons"]
                         if row["identity"] == ("transformations", "transformations/fruit.json", 0))
        self.assertEqual(transform["status"], "unavailable")
        self.assertIsNone(transform.get("actuals_equal"))
        self.assertEqual(report["accounting"]["paired_cases"], 0)

    def test_changed_observation_remains_measurable_as_inequality(self):
        batch = self.batch
        rust = copy.deepcopy(batch["native"])
        rust["side"] = "rust"
        rust["producer"] = paired_report.PRODUCERS["rust"]
        rust["rows"][0]["observation"] = not rust["rows"][0]["observation"]
        rust["rows"][0]["assertion"] = "fail"
        result = paired_report.report(batch["discovery"], batch["native"], rust)
        operator = next(row for row in result["comparisons"]
                        if row["identity"] == ("operators", "operators/fruit.json", 0))
        self.assertEqual(operator["status"], "compared")
        self.assertFalse(operator["actuals_equal"])
        native_row = operator["native"]["outcomes"][0]
        rust_row = operator["rust"]["outcomes"][0]
        self.assertEqual(native_row["observation"], True)
        self.assertNotEqual(native_row["assertion"], rust_row["assertion"])

    def test_both_producers_wrong_still_preserves_actual_and_fixture_verdicts(self):
        batch = self.batch
        native, rust = copy.deepcopy(batch["native"]), copy.deepcopy(batch["rust"])
        # Fruit operator ordinal 0 expects true. Both independent producers
        # report false: agreement with one another is not fixture success.
        for stream in (native, rust):
            row = next(row for row in stream["rows"]
                       if row["category"] == "operators" and row["ordinal"] == 0)
            row["observation"] = False
            row["assertion"] = "fail"
        result = paired_report.report(batch["discovery"], native, rust)
        operator = next(row for row in result["comparisons"]
                        if row["identity"] == ("operators", "operators/fruit.json", 0))
        self.assertEqual(operator["status"], "compared")
        self.assertTrue(operator["actuals_equal"])
        for side in ("native", "rust"):
            projected = operator[side]["operator_comparison"]
            self.assertFalse(projected["observation"])
            self.assertFalse(projected["observation_agrees_with_fixture"])
            # The producer's assertion correctly reports that its observation
            # failed the fixture, even though the observation itself is wrong.
            self.assertTrue(projected["assertion_consistent_with_observation"])

    def test_missing_expected_is_separate_from_trusted_actual(self):
        batch = self.batch
        native, rust = copy.deepcopy(batch["native"]), copy.deepcopy(batch["rust"])
        for stream in (native, rust):
            row = next(row for row in stream["rows"]
                       if row["category"] == "operators" and row["ordinal"] == 0)
            row["expected_raw"] = None
            row["expected"] = None
        discovery = copy.deepcopy(batch["discovery"])
        case = next(case for file in discovery["files"]
                    if file.get("path") == "operators/fruit.json"
                    for case in file.get("cases", []) if case.get("identity", {}).get("ordinal") == 0)
        case["case"].pop("ret")
        result = paired_report.report(discovery, native, rust)
        operator = next(row for row in result["comparisons"]
                        if row["identity"] == ("operators", "operators/fruit.json", 0))
        self.assertEqual(operator["status"], "compared")
        self.assertTrue(operator["actuals_equal"])
        for side in ("native", "rust"):
            projected = operator[side]["operator_comparison"]
            self.assertTrue(projected["measurement_valid"])
            self.assertEqual(projected["expectation_status"], "missing")
            self.assertIsNone(projected["observation_agrees_with_fixture"])

    def test_changed_or_missing_source_cannot_be_measured(self):
        batch = self.batch
        path = Path(batch["discovery"]["source_root"]) / "operators/fruit.json"
        original = path.read_bytes()
        sources = {name: {"bytes": base64.b64decode(encoded),
                          "sha256": hashlib.sha256(base64.b64decode(encoded)).hexdigest()}
                   for name, encoded in batch["source_bytes_base64"].items()}
        try:
            path.write_bytes(original + b" ")
            with self.assertRaisesRegex(ValueError, "source changed"):
                fruit_operator_batch._verify_discovery_sources(batch["discovery"], sources)
            path.unlink()
            with self.assertRaisesRegex(ValueError, "source is unavailable"):
                fruit_operator_batch._verify_discovery_sources(batch["discovery"], sources)
        finally:
            path.write_bytes(original)
        fruit_operator_batch._verify_discovery_sources(batch["discovery"], sources)

    def test_missing_or_changed_original_case_binding_is_rejected(self):
        batch = self.batch
        bindings = copy.deepcopy(batch["bindings"])
        sources = {name: {"bytes": base64.b64decode(encoded),
                          "sha256": hashlib.sha256(base64.b64decode(encoded)).hexdigest()}
                   for name, encoded in batch["source_bytes_base64"].items()}
        with self.assertRaisesRegex(ValueError, "missing or extra"):
            fruit_operator_batch._verify_case_bindings(
                batch["discovery"], sources, bindings[:-1])
        bindings[0]["case"]["input"] = "changed-fruit"
        with self.assertRaisesRegex(ValueError, "binding changed"):
            fruit_operator_batch._verify_case_bindings(
                batch["discovery"], sources, bindings)

    def test_sparse_operator_projection_keeps_original_file_ordinals(self):
        # A real unsupported source row sits between two observed operator rows.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "operators" / "fruit.json"
            path.parent.mkdir()
            cases = [
                {"type": "op", "name": "contains", "input": "apple", "param": "app", "ret": 1},
                None,
                {"type": "op", "name": "contains", "input": "pear", "param": "zzz", "ret": 0},
            ]
            raw = __import__("json").dumps(cases, separators=(",", ":")).encode()
            path.write_bytes(raw)
            discovered, _, ledger = extract.extract(root, "synthetic-sparse-fruit-v1")
            digest = hashlib.sha256(raw).hexdigest()
            bindings = [{"identity": {"category": row["category"], "path": row["source"],
                                       "ordinal": row["ordinal"]},
                         "source_sha256": digest, "case": row["case"],
                         "input_bytes": row["case"]["input"].encode()}
                        for row in discovered]
            native = fruit_operator_batch._native_rows(ledger, bindings)
            rust = fruit_operator_batch._rust_rows(bindings)
            self.assertEqual([row["ordinal"] for row in native], [0, 2])
            self.assertEqual([row["ordinal"] for row in rust], [0, 2])
            self.assertEqual(ledger["counts"]["unresolved_cases"], 1)
            self.assertEqual([row["effective_input_hex"] for row in native],
                             [row["effective_input_hex"] for row in rust])

    def test_rust_unsupported_operator_isolated_from_supported_siblings(self):
        # Tiny in-memory declarations exercise real producer protocol; the
        # unsupported sibling must remain explicit without suppressing peers.
        digest = "0" * 64
        bindings = []
        for ordinal, name, value, param in (
                (0, "contains", "apple", "app"),
                (1, "futureSyntheticOperator", "pear", "p"),
                (2, "streq", "pear", "pear")):
            case = {"name": name, "input": value, "param": param, "ret": 1}
            bindings.append({"identity": {"category": "operators", "path": "synthetic.json",
                                            "ordinal": ordinal},
                             "source_sha256": digest, "case": case,
                             "input_bytes": value.encode()})
        rows = fruit_operator_batch._rust_rows(bindings)
        self.assertEqual([row["ordinal"] for row in rows], [0, 1, 2])
        self.assertIsNone(rows[0]["adapter_error"])
        self.assertEqual(rows[1]["adapter_error"], "unsupported_operator")
        self.assertIsNone(rows[1]["observation"])
        self.assertTrue(rows[2]["observation"])

    def test_native_unsupported_operator_isolated_from_supported_siblings(self):
        # Use a real source snapshot/ledger and native adapter protocol, not a
        # mocked response. The unknown operator is one declared sibling only.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "operators" / "synthetic.json"
            path.parent.mkdir()
            cases = [
                {"type": "op", "name": "contains", "input": "apple", "param": "app", "ret": 1},
                {"type": "op", "name": "futureSyntheticOperator", "input": "pear", "param": "p", "ret": 1},
                {"type": "op", "name": "streq", "input": "pear", "param": "pear", "ret": 1},
            ]
            raw = __import__("json").dumps(cases, separators=(",", ":")).encode()
            path.write_bytes(raw)
            digest = hashlib.sha256(raw).hexdigest()
            discovered, _, ledger = extract.extract(root, "synthetic-native-siblings-v1")
            bindings = [{"identity": {"category": row["category"], "path": row["source"],
                                       "ordinal": row["ordinal"]}, "source_sha256": digest,
                         "case": row["case"], "input_bytes": row["case"]["input"].encode()}
                        for row in discovered]
            rows = fruit_operator_batch._native_rows(ledger, bindings)
            self.assertEqual([row["ordinal"] for row in rows], [0, 1, 2])
            self.assertEqual([rows[i]["observation"] for i in (0, 2)], [True, True])
            self.assertIsNone(rows[1]["observation"])
            self.assertEqual(rows[1]["adapter_error"], "unsupported_operator")
            self.assertEqual([rows[i]["assertion"] for i in (0, 2)], ["pass", "pass"])
            rust_rows = fruit_operator_batch._rust_rows(bindings)
            report = paired_report.report(ledger,
                {"side": "native", "producer": paired_report.PRODUCERS["native"],
                 "source_sha256": "per-row", "rows": rows},
                {"side": "rust", "producer": paired_report.PRODUCERS["rust"],
                 "source_sha256": "per-row", "rows": rust_rows})
            self.assertEqual(len(report["comparisons"]), 3)
            self.assertEqual([item["status"] for item in report["comparisons"]],
                             ["compared", "unavailable", "compared"])
            unsupported = report["comparisons"][1]
            self.assertIsNone(unsupported["native"]["outcomes"][0]["observation"])
            self.assertEqual(unsupported["native"]["outcomes"][0]["adapter_error"],
                             "unsupported_operator")


if __name__ == "__main__":
    unittest.main()
