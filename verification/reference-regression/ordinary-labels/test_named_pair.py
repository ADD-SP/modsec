"""Negative KATs for the narrow file-pair coordinator."""
import hashlib
import importlib.util
import pathlib
import sys
import unittest

PATH = pathlib.Path(__file__).with_name("run_named_pair.py")
sys.path.insert(0, str(PATH.parent.parent))
spec = importlib.util.spec_from_file_location("named_pair", PATH)
coordinator = importlib.util.module_from_spec(spec)
spec.loader.exec_module(coordinator)


class CoordinatorValidation(unittest.TestCase):
    def test_rust_actual_call_is_projected_from_public_output(self):
        from stage_projection import project_pair
        binding = ("READ binding=ordinary-labels/explicit-named-kat bytes=286 "
                   f"bytes_hex={coordinator.EXPECTED.hex()}\n")
        raw = (binding + "CALL transaction=post stage=request_headers state=called result=Ok(Deny { status: 418, rule_id: 6502 })\n"
               "KAT method=POST outcome=Deny { status: 418, rule_id: 6502 } rust_result=Ok(Deny { status: 418, rule_id: 6502 }) host_effect=intervention status=418 messages=2 id=6501 msg=fruit method data=method-data tags=fruit:synthetic,fruit:ordered\n"
               "CALL transaction=fresh_get stage=request_headers state=called result=Ok(Continue)\n"
               "NONMATCH method=GET outcome=Continue rust_result=Ok(Continue) host_effect=continue messages=0\n")
        rust = coordinator.parse_client("rust", raw.encode(), b"", 0, coordinator.EXPECTED_SHA256, 286)
        identity = {"suite": "ordinary-labels", "revision": "local-kat-v1", "root": str(PATH.parent),
                    "relative_path": "fixtures.rules", "source_sha256": coordinator.EXPECTED_SHA256,
                    "ordinal": 0, "base": "native-rust", "stage": "named_post_kat", "transaction": "post"}
        report = rust.stage_record("rust", identity)
        self.assertEqual(report["actual"]["api_calls"][0]["result"],
                         {"type": "rust_result_debug", "value": "Ok(Deny { status: 418, rule_id: 6502 })"})
        self.assertEqual(report["actual"]["api_calls"][0]["transaction"], "post")
        self.assertEqual(report["actual"]["api_calls"][1]["transaction"], "fresh_get")

    def test_live_producer_requires_calls_and_malformed_call_is_not_dropped(self):
        valid = ("READ binding=ordinary-labels/explicit-named-kat bytes=286 "
                 f"bytes_hex={coordinator.EXPECTED.hex()}\n"
                 "KAT method=POST outcome=Continue rust_result=Ok(Continue) host_effect=continue messages=1 id=6501 msg=fruit method data=method-data tags=fruit:synthetic,fruit:ordered\n"
                 "NONMATCH method=GET outcome=Continue rust_result=Ok(Continue) host_effect=continue messages=0\n")
        with self.assertRaisesRegex(SystemExit, "omitted actual API call"):
            coordinator.parse_client("rust", valid.encode(), b"", 0,
                                     coordinator.EXPECTED_SHA256, 286, require_calls=True)
        malformed = valid.replace("KAT method", "CALL transaction=post stage=request_headers state=called result=\nKAT method")
        with self.assertRaisesRegex(SystemExit, "malformed API call"):
            coordinator.parse_client("rust", malformed.encode(), b"", 0,
                                     coordinator.EXPECTED_SHA256, 286)
        # Historic well-formed output stays readable, but absence is explicit.
        legacy = coordinator.parse_client("rust", valid.encode(), b"", 0,
                                          coordinator.EXPECTED_SHA256, 286)
        record = legacy.stage_record("rust", {})["actual"]
        self.assertEqual(record["api_calls"], [])
        self.assertEqual(record["api_calls_availability"], "unavailable")

    def test_native_call_ledger_requires_real_ordered_records_and_retains_position(self):
        valid = ("READ binding=ordinary-labels/explicit-named-kat bytes=286 "
                 f"bytes_hex={coordinator.EXPECTED.hex()}\n")
        # The public v3.0.17 methods used by this KAT return true (1), including
        # processConnection, processURI, addRequestHeader and processRequestHeaders.
        calls = [("post", stage, code) for stage, code in
                 (("connection", 1), ("uri", 1), ("header", 1), ("request_headers", 1))]
        calls += [("fresh_get", stage, code) for stage, code in
                  (("connection", 1), ("uri", 1), ("request_headers", 1))]
        raw = "".join(f"CALL transaction={tx} stage={stage} state=called return_code={code}\n"
                      for tx, stage, code in calls)
        raw += ("KAT method=POST expected_outcome=Continue phase_return=1 host_effect=continue messages=1 id=6501 msg=fruit method data=method-data tags=fruit:synthetic,fruit:ordered\n"
                "NONMATCH method=GET expected_outcome=Continue phase_return=1 host_effect=continue messages=0\n")
        observation = coordinator.parse_client("native", (valid + raw).encode(), b"", 0,
                                               coordinator.EXPECTED_SHA256, 286)
        record = observation.stage_record("native", {"suite": "kat"})
        ledger = record["observation"]["api_calls"]
        self.assertEqual([item["source_index"] for item in ledger], list(range(1, 8)))
        self.assertEqual([item["result"]["value"] for item in ledger], [1] * 7)
        with self.assertRaises(SystemExit):
            coordinator.parse_client("native", (valid + raw.replace("stage=uri", "stage=header", 1)).encode(),
                                     b"", 0, coordinator.EXPECTED_SHA256, 286)

    def test_synthetic_partial_failure_ledger_survives_stage_accounting(self):
        """A synthetic native failure ledger retains calls and omits unissued suffixes."""
        from stage_projection import project_pair
        identity = {"suite": "ordinary-labels", "revision": "local-kat-v1",
                    "root": str(PATH.parent), "relative_path": "fixtures.rules",
                    "source_sha256": coordinator.EXPECTED_SHA256, "ordinal": 0,
                    "base": "native-rust", "stage": "named_post_kat", "transaction": "post"}
        calls = [
            {"source_index": 0, "transaction": "post", "stage": "connection",
             "state": "called", "result": {"type": "native_integer", "value": 1}, "result_availability": "available"},
            {"source_index": 1, "transaction": "post", "stage": "uri",
             "state": "called", "result": {"type": "native_integer", "value": -1}, "result_availability": "available"},
        ]
        native = coordinator.ClientObservation(
            "native", 3, b"synthetic failure fixture", b"INVOCATION_ERROR",
            coordinator.Binding("ordinary-labels/explicit-named-kat", 286,
                                coordinator.EXPECTED_SHA256),
            coordinator.KatObservation("POST", None, "Continue", 0, 0, "", "", (),
                                       None, None, "unavailable"),
            coordinator.NonmatchObservation("GET", None, "Continue", 0, None, None,
                                            "unavailable"), tuple(calls))
        rust = coordinator.parse_client("rust", (
            "READ binding=ordinary-labels/explicit-named-kat bytes=286 "
            f"bytes_hex={coordinator.EXPECTED.hex()}\n"
            "KAT method=POST outcome=Continue rust_result=Ok(Continue) host_effect=continue messages=0 id=0 msg= data=synthetic tags=fruit:synthetic,fruit:ordered\n"
            "NONMATCH method=GET outcome=Continue rust_result=Ok(Continue) host_effect=continue messages=0\n"
        ).encode(), b"", 0, coordinator.EXPECTED_SHA256, 286)
        report = project_pair(native.stage_record("native", identity),
                              rust.stage_record("rust", identity),
                              {"suite": "ordinary-labels", "revision": "local-kat-v1",
                               "base": "native-rust", "root": str(PATH.parent),
                               "relative_path": "fixtures.rules", "source_sha256": coordinator.EXPECTED_SHA256,
                               "ordinal": 0, "stage": "named_post_kat", "transaction": "post",
                               "bindings": []}, ["message_count"])
        self.assertEqual([(c["stage"], c["result"]["value"]) for c in
                          report["native"]["record"]["observation"]["api_calls"]],
                         [("connection", 1), ("uri", -1)])
        self.assertEqual(report["native"]["record"]["original"]["returncode"], 3)
        self.assertEqual(report["mapping"]["reliability"], "unavailable_or_unreliable")

    def test_expected_bytes_are_independent_and_exact(self):
        self.assertEqual(len(coordinator.EXPECTED), 286)
        self.assertEqual(hashlib.sha256(coordinator.EXPECTED).hexdigest(),
                         coordinator.EXPECTED_SHA256)
        self.assertNotEqual(coordinator.EXPECTED, PATH.with_name("fixtures.rules").read_bytes() + b"x")

    def test_changed_bytes_rejected(self):
        changed = PATH.with_name("fixtures.rules").read_bytes() + b"# changed\n"
        self.assertNotEqual(changed, coordinator.EXPECTED)

    def test_missing_or_ambiguous_binding_rejected(self):
        with self.assertRaises(SystemExit):
            coordinator.parse_client("rust", b"KAT\nNONMATCH\n", b"", 0, coordinator.EXPECTED_SHA256, 286)
        valid = ("READ binding=ordinary-labels/explicit-named-kat bytes=286 "
                 f"bytes_hex={coordinator.EXPECTED.hex()}")
        with self.assertRaises(SystemExit):
            coordinator.parse_client("rust", (valid + "\n" + valid).encode(), b"", 0, coordinator.EXPECTED_SHA256, 286)

    def test_substituted_output_rejected(self):
        valid = ("READ binding=ordinary-labels/explicit-named-kat bytes=286 "
                 f"bytes_hex={coordinator.EXPECTED.hex()}")
        with self.assertRaises(SystemExit):
            coordinator.parse_client("rust", (valid + "\nKAT method=GET\nNONMATCH method=GET outcome=Continue messages=0").encode(),
                                     b"", 0, coordinator.EXPECTED_SHA256, 286)

    def test_valid_output_preserves_raw_stream_and_typed_binding(self):
        lines = ("READ binding=ordinary-labels/explicit-named-kat bytes=286 "
                 f"bytes_hex={coordinator.EXPECTED.hex()}\n"
                 "KAT method=POST outcome=Continue rust_result=Ok(Continue) host_effect=continue messages=1 id=6501 msg=fruit method "
                 "data=method-data tags=fruit:synthetic,fruit:ordered\n"
                 "NONMATCH method=GET outcome=Continue rust_result=Ok(Continue) host_effect=continue messages=0\n").encode()
        stderr = b"client diagnostic\n"
        result = coordinator.parse_client("rust", lines, stderr, 0, coordinator.EXPECTED_SHA256, 286)
        self.assertEqual(result.stdout, lines)
        self.assertEqual(result.stderr, stderr)
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.binding, coordinator.Binding(
            "ordinary-labels/explicit-named-kat", 286, coordinator.EXPECTED_SHA256))
        self.assertEqual(result.kat, coordinator.KatObservation(
            "POST", "Continue", None, 1, 6501, "fruit method", "method-data",
            ("fruit:synthetic", "fruit:ordered"), None, "Ok(Continue)", "continue", None))
        self.assertEqual(result.nonmatch, coordinator.NonmatchObservation("GET", "Continue", None, 0, None, "Ok(Continue)", "continue"))

    def test_native_status_is_measured_not_an_expected_assertion(self):
        line = ("READ binding=ordinary-labels/explicit-named-kat bytes=286 "
                f"bytes_hex={coordinator.EXPECTED.hex()}\n"
                "KAT method=POST expected_outcome=Continue phase_return=1 host_effect=continue status=200 messages=1 id=6501 msg=fruit method "
                "data=method-data tags=fruit:synthetic,fruit:ordered\n"
                "NONMATCH method=GET expected_outcome=Continue phase_return=1 host_effect=continue status=200 messages=0\n").encode()
        result = coordinator.parse_client("native", line, b"", 0, coordinator.EXPECTED_SHA256, 286)
        self.assertIsNone(result.kat.outcome)
        self.assertEqual(result.kat.expected_state_assertion, "Continue")
        self.assertEqual(result.kat.status, 200)
        self.assertEqual(result.nonmatch.status, 200)

    def test_measured_records_reach_stage_projection(self):
        from stage_projection import project_pair
        line = ("READ binding=ordinary-labels/explicit-named-kat bytes=286 "
                f"bytes_hex={coordinator.EXPECTED.hex()}\n"
                "KAT method=POST outcome=Continue rust_result=Ok(Continue) host_effect=continue messages=1 id=6501 msg=fruit method "
                "data=method-data tags=fruit:synthetic,fruit:ordered\n"
                "NONMATCH method=GET outcome=Continue rust_result=Ok(Continue) host_effect=continue messages=0\n").encode()
        n = coordinator.parse_client("native", line, b"native diagnostic", 0, coordinator.EXPECTED_SHA256, 286)
        r = coordinator.parse_client("rust", line, b"rust diagnostic", 0, coordinator.EXPECTED_SHA256, 286)
        result = coordinator.project_pair(n, r, coordinator.EXPECTED)
        reports = result["stages"]
        self.assertEqual([x["report"]["actual_fields"][0]["disposition"] for x in reports], ["equal", "equal"])
        self.assertEqual([x["report"]["mapping"]["identity"]["stage"] for x in reports], ["named_post_kat", "fresh_get_nonmatch"])
        self.assertEqual(reports[1]["report"]["actual_fields"][0]["native"], 0)
        self.assertEqual(result["stages"][0]["report"]["native"]["record"]["original"]["stderr"], b"native diagnostic")
        kat_report = reports[0]["report"]
        measured = {item["field"]: item for item in kat_report["actual_fields"]}
        self.assertEqual([measured[key]["disposition"] for key in ("message", "logdata", "tags")],
                         ["equal", "equal", "equal"])
        self.assertEqual(measured["tags"]["native"], ["fruit:synthetic", "fruit:ordered"])
        self.assertEqual(reports[1]["report"]["actual_fields"][0]["disposition"], "equal")

        def project(native=n, rust=r):
            return coordinator.project_pair(native, rust, coordinator.EXPECTED)["stages"]

        # The selected observed ID, not the expected fixture ID, is bound to
        # its labels. This legacy protocol does not emit complete records.
        changed_id = coordinator.parse_client("rust", line.replace(b"id=6501", b"id=6509"),
                                               b"", 0, coordinator.EXPECTED_SHA256, 286)
        id_report = coordinator.project_pair(n, changed_id, coordinator.EXPECTED)
        id_fields = {f["field"]: f for f in id_report["stages"][0]["report"]["actual_fields"]}
        self.assertEqual(id_fields["rule_id"]["disposition"], "different")
        self.assertEqual(id_fields["tags"]["disposition"], "equal")
        self.assertEqual(id_fields["messages"]["availability"], "unavailable")
        # GET's observed count must not be hard-coded to zero by the parser.
        changed_get = coordinator.parse_client("rust", line.replace(b"messages=0", b"messages=1"),
                                                b"", 0, coordinator.EXPECTED_SHA256, 286)
        get_report = coordinator.project_pair(n, changed_get, coordinator.EXPECTED)
        self.assertEqual(get_report["stages"][1]["report"]["actual_fields"][0]["disposition"], "different")

        # Declared source order must resolve the exact stage at that index on both sides.
        class Swapped:
            def stage_record(self, side, identity):
                record = r.stage_record(side, identity)
                record["actual"]["stages"].reverse()
                return record
        self.assertEqual(project(rust=Swapped())[0]["report"]["actual_fields"][0]["disposition"], "not_comparable")
        class Missing:
            def stage_record(self, side, identity):
                record = r.stage_record(side, identity)
                record["actual"]["stages"].pop()
                return record
        self.assertEqual(project(rust=Missing())[1]["report"]["mapping"]["reliability"], "unavailable_or_unreliable")
        class Ambiguous:
            def stage_record(self, side, identity):
                record = r.stage_record(side, identity)
                record["actual"]["stages"].append(dict(record["actual"]["stages"][0]))
                return record
        self.assertEqual(project(rust=Ambiguous())[0]["report"]["actual_fields"][0]["disposition"], "not_comparable")

        # Syntactically valid measured disagreements survive parsing and projection.
        altered = line.replace(b"messages=1", b"messages=0", 1)
        changed = coordinator.parse_client("rust", altered, b"diagnostic", 0,
                                           coordinator.EXPECTED_SHA256, 286)
        changed_report = coordinator.project_pair(n, changed, coordinator.EXPECTED)["stages"][0]["report"]
        fields = {item["field"]: item for item in changed_report["actual_fields"]}
        self.assertEqual(fields["message_count"]["disposition"], "different")
        self.assertEqual(fields["message_count"]["rust"], 0)
        self.assertEqual(changed_report["rust"]["record"]["original"]["stderr"], b"diagnostic")
        changed_outcome = line.replace(b"outcome=Continue", b"outcome=Stop", 1)
        changed_outcome = changed_outcome.replace(b"rust_result=Ok(Continue)", b"rust_result=Ok(Stop)", 1)
        changed = coordinator.parse_client("rust", changed_outcome, b"", 0,
                                           coordinator.EXPECTED_SHA256, 286)
        changed_report = coordinator.project_pair(n, changed, coordinator.EXPECTED)["stages"][0]["report"]
        fields = {item["field"]: item for item in changed_report["actual_fields"]}
        self.assertEqual(fields["outcome"]["disposition"], "invalid_or_missing")
        # Native expected_outcome is assertion-only, not an observed outcome.
        # Preserve the changed Rust observation without claiming cross-client parity.
        self.assertIsNone(fields["outcome"]["native"])
        self.assertEqual(fields["outcome"]["rust"], "Stop")
        self.assertEqual(fields["rust_result"]["disposition"], "different")
        self.assertEqual(changed_report["rust"]["record"]["actual"]["stages"][0]["outcome"], "Stop")
        self.assertEqual(changed_report["rust"]["record"]["actual"]["stages"][0]["rust_result"], "Ok(Stop)")
        # Actual empty strings and repeated tags are values, not absence or deduplicated metadata.
        repeated = line.replace(b"msg=fruit method", b"msg=").replace(
            b"data=method-data", b"data=").replace(b"fruit:synthetic,fruit:ordered", b"fruit:synthetic,fruit:synthetic")
        changed = coordinator.parse_client("rust", repeated, b"", 0,
                                           coordinator.EXPECTED_SHA256, 286)
        changed_report = coordinator.project_pair(n, changed, coordinator.EXPECTED)["stages"][0]["report"]
        fields = {item["field"]: item for item in changed_report["actual_fields"]}
        self.assertEqual(fields["message"]["rust"], "")
        self.assertEqual(fields["logdata"]["rust"], "")
        self.assertEqual(fields["tags"]["rust"], ["fruit:synthetic", "fruit:synthetic"])
        self.assertEqual(fields["message"]["disposition"], "different")


class CompleteOrdinaryReportKats(unittest.TestCase):
    """Only explicitly supplied in-memory fruit records; no producer execution."""

    def observations(self):
        from dataclasses import replace
        labels = [{"rule_id": 6501, "message": "fruit method", "logdata": "pear",
                   "tags": ["fruit:apple", "fruit:apple", "fruit:pear"]},
                  {"rule_id": 6502, "message": "fruit second", "logdata": "",
                   "tags": []}]
        kat = coordinator.KatObservation("POST", "Continue", None, 2, 6501,
                    "fruit method", "pear", ("fruit:apple", "fruit:apple", "fruit:pear"),
                    None, "Ok(Continue)", "continue", retained_messages=labels)
        get = coordinator.NonmatchObservation("GET", "Continue", None, 0,
                    None, "Ok(Continue)", "continue", retained_messages=[])
        binding = coordinator.Binding("synthetic fruit", 286, coordinator.EXPECTED_SHA256)
        return tuple(coordinator.ClientObservation(side, 0, b"synthetic fruit", b"", binding,
                     replace(kat), replace(get)) for side in ("native", "rust"))

    def full_report(self, n, r):
        from inventory_report import assemble_summary
        out = coordinator.project_pair(n, r, coordinator.EXPECTED)
        reports = [stage["report"] for stage in out["stages"]]
        out["summary"] = assemble_summary({}, reports, {}, {}, [], [], [])
        return out

    def fields(self, out, stage=0):
        return {f["field"]: f for f in out["stages"][stage]["report"]["actual_fields"]}

    def test_complete_positive_and_changed_only_observed_rule_identity(self):
        import copy
        from dataclasses import replace
        n, r = self.observations()
        equal = self.full_report(n, r)
        self.assertTrue(all(self.fields(equal)[k]["disposition"] == "equal"
                            for k in ("rule_id", "message", "logdata", "tags", "messages")))
        self.assertEqual(self.fields(equal, 1)["messages"]["native"], [])
        self.assertEqual(self.fields(equal, 1)["messages"]["disposition"], "equal")
        self.assertEqual(self.fields(equal, 1)["tags"]["disposition"], "invalid_or_missing")
        changed = copy.deepcopy(r.kat.retained_messages)
        changed[0]["rule_id"] = 6509
        r = replace(r, kat=replace(r.kat, rule_id=6509, retained_messages=changed))
        different = self.full_report(n, r)
        self.assertEqual(self.fields(different)["messages"]["disposition"], "different")
        self.assertEqual(self.fields(different)["rule_id"]["disposition"], "different")
        self.assertEqual(self.fields(different)["tags"]["disposition"], "equal")
        self.assertEqual(self.fields(equal, 1), self.fields(different, 1))
        self.assertEqual(equal["summary"]["measured_actual_field_count"],
                         different["summary"]["measured_actual_field_count"])
        self.assertEqual(different["summary"]["actual_comparison_count"], 2)

    def test_missing_null_malformed_and_empty_are_not_interchangeable(self):
        from dataclasses import replace
        n, r = self.observations()
        baseline = self.full_report(n, r)
        for invalid in (None, [None], [{"rule_id": True}], [{"tags": None}], "fruit"):
            with self.subTest(invalid=invalid):
                out = self.full_report(n, replace(r, kat=replace(r.kat, retained_messages=invalid)))
                row = self.fields(out)["messages"]
                self.assertEqual((row["disposition"], row["availability"]),
                                 ("invalid_or_missing", "unavailable"))
                self.assertEqual(out["summary"]["measured_actual_field_count"],
                                 baseline["summary"]["measured_actual_field_count"] - 1)
                self.assertEqual(self.fields(out, 1)["messages"]["disposition"], "equal")
        # Full ordered records are distinct from selected label channels.
        empty = self.full_report(n, replace(r, kat=replace(r.kat, messages=0, rule_id=0, retained_messages=[])))
        self.assertEqual(self.fields(empty)["messages"]["disposition"], "different")
        self.assertEqual(self.fields(empty)["message_count"]["disposition"], "different")
        both_empty = self.full_report(
            replace(n, kat=replace(n.kat, messages=0, rule_id=0, retained_messages=[])),
            replace(r, kat=replace(r.kat, messages=0, rule_id=0, retained_messages=[])))
        self.assertEqual(self.fields(both_empty)["messages"]["disposition"], "equal")

    def test_order_repetition_and_get_unavailability_are_local(self):
        import copy
        from dataclasses import replace
        n, r = self.observations()
        for change in ("message_order", "tag_order", "tag_repeat", "null_tags", "empty_tags", "missing_rule_id"):
            labels = copy.deepcopy(r.kat.retained_messages)
            if change == "message_order":
                labels.reverse()
            elif change == "tag_order":
                labels[0]["tags"].reverse()
            elif change == "tag_repeat":
                labels[0]["tags"].pop(0)
            elif change == "missing_rule_id":
                labels[0].pop("rule_id")
            else:
                labels[0]["tags"] = None if change == "null_tags" else []
            out = self.full_report(n, replace(r, kat=replace(r.kat, retained_messages=labels)))
            self.assertEqual(self.fields(out)["messages"]["disposition"],
                             "invalid_or_missing" if change in ("null_tags", "missing_rule_id") else "different")
            self.assertEqual(self.fields(out, 1)["messages"]["disposition"], "equal")
        before = self.full_report(n, r)
        missing_get = self.full_report(n, replace(r, nonmatch=replace(r.nonmatch, retained_messages=None)))
        self.assertEqual(self.fields(missing_get, 1)["message_count"]["disposition"], "equal")
        self.assertEqual(self.fields(missing_get, 1)["messages"]["disposition"], "invalid_or_missing")
        self.assertEqual(missing_get["summary"]["measured_actual_field_count"],
                         before["summary"]["measured_actual_field_count"] - 1)
        self.assertEqual(self.fields(missing_get)["messages"]["disposition"], "equal")

    def test_legacy_protocol_cannot_attest_complete_messages(self):
        from dataclasses import replace
        n, r = self.observations()
        n = replace(n, kat=replace(n.kat, retained_messages=None),
                    nonmatch=replace(n.nonmatch, retained_messages=None))
        r = replace(r, kat=replace(r.kat, retained_messages=None),
                    nonmatch=replace(r.nonmatch, retained_messages=None))
        out = self.full_report(n, r)
        for i in (0, 1):
            self.assertEqual(self.fields(out, i)["messages"]["availability"], "unavailable")
            self.assertEqual(self.fields(out, i)["messages"]["disposition"], "invalid_or_missing")
        self.assertEqual(self.fields(out)["rule_id"]["disposition"], "equal")
        # Placeholder selected ID and labels are not genuine observations.
        absent = self.full_report(n, replace(r, kat=replace(r.kat, messages=0, rule_id=0)))
        for field in ("rule_id", "message", "logdata", "tags"):
            self.assertEqual(self.fields(absent)[field]["disposition"], "invalid_or_missing")


if __name__ == "__main__":
    unittest.main()
