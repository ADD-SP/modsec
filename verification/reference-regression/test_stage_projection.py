import unittest
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stage_projection import IDENTITY, project_pair

def phase_call_ledger():
    return [
        {"stage": "request_headers", "state": "called", "return_code": 0, "return_code_availability": "available"},
        {"stage": "request_body", "state": "omitted", "return_code": None, "return_code_availability": "unavailable"},
        {"stage": "response_headers", "state": "called", "return_code": 0, "return_code_availability": "available"},
        {"stage": "response_body", "state": "called", "return_code": 0, "return_code_availability": "available"},
        {"stage": "logging", "state": "called", "return_code": None, "return_code_availability": "unavailable"},
    ]


def records(a="apple", b="apple", assertions=("pass", "pass")):
    declaration = dict(zip(IDENTITY, ("synthetic-fruit", "r1", "/synthetic", "pear.json", "a" * 64, 0, "base-x", "headers", "txn-1")))
    declaration["bindings"] = {"native": {"ordinal": 0, "stage": "headers", "transaction": "txn-1"},
                               "rust": {"ordinal": 0, "stage": "headers", "transaction": "txn-1"}}
    common = {key: declaration[key] for key in IDENTITY if key not in ("stage", "transaction")}
    native = {**common, "reliability": "reliable", "raw_reference": "native-ref", "original": {"label": "apple"}, "assertion": assertions[0],
              "observation": {"stages": [{"stage": "headers", "transaction": "txn-1", "status": a}]}}
    rust = {**common, "reliability": "reliable", "raw_reference": "rust-ref", "original": {"label": "banana"}, "assertion": assertions[1],
            "actual": {"stages": [{"stage": "headers", "transaction": "txn-1", "status": b}]}}
    return native, rust, declaration


class ProjectionTests(unittest.TestCase):
    def test_supplied_native_and_rust_labels_reach_complete_bound_report(self):
        """Both optional channels are measured; absent native output stays absent."""
        import copy
        from inventory_report import assemble_summary
        from stage_projection import (adapt_native_batch, adapt_rust_batch,
                                      NATIVE_BATCH_SCHEMA, RUST_BATCH_SCHEMA)
        labels = [{"rule_id": 41, "message": "pear", "logdata": "",
                   "tags": ["fruit:a", "fruit:a", "fruit:b"]}]
        stages = [{"stage": "headers", "messages": labels, "tags": labels[0]["tags"]},
                  {"stage": "get", "messages": []}]
        nrow = {"source_root": "/synthetic", "relative_path": "pear.json", "source_sha256": "a"*64,
                "ordinal": 0, "execution": "child_result_valid", "child_exit_code": 0,
                "observation": {"stages": copy.deepcopy(stages), "phase_calls": phase_call_ledger()}}
        rrow = {"root": "/synthetic", "path": "pear.json", "source_file_sha256": "a"*64,
                "ordinal": 0, "disposition": "all_phases_observed_incomplete",
                "actual": {"stages": copy.deepcopy(stages)}}
        def compare():
            out = []
            for index, (stage, transaction) in enumerate((("headers", "txn-1"), ("get", "txn-2"))):
                n, r, declaration = records()
                declaration.update(stage=stage, transaction=transaction)
                declaration["bindings"] = {side: {"ordinal": 0, "source_index": index,
                    "stage": stage, "transaction": transaction} for side in ("native", "rust")}
                binding = {**{key: declaration[key] for key in IDENTITY if key not in ("stage", "transaction")},
                    "source_root": "/synthetic", "raw_reference": "in-memory fruit",
                    "stage_bindings": [{"source_index": i, "source_stage": name,
                        "stage": name, "transaction": tx} for i, (name, tx) in
                        enumerate((("headers", "txn-1"), ("get", "txn-2")))]}
                n = adapt_native_batch(nrow, {**binding, "producer_schema": NATIVE_BATCH_SCHEMA})
                r = adapt_rust_batch(rrow, {**binding, "producer_schema": RUST_BATCH_SCHEMA})
                out.append(project_pair(n, r, declaration, ["messages", "tags"]))
            summary = assemble_summary({}, out, {}, {}, [], [], [])
            return out, summary
        out, summary = compare()
        self.assertEqual(out[0]["actual_fields"][0]["disposition"], "equal")
        self.assertEqual(out[1]["actual_fields"][0]["native"], [])
        self.assertEqual(out[1]["actual_fields"][0]["disposition"], "equal")
        self.assertEqual(out[1]["actual_fields"][1]["availability"], "unavailable")
        self.assertEqual(summary["measured_actual_field_count"], 3)
        self.assertEqual(summary["receipt_admitted_count"], 0)
        rrow["actual"]["stages"][0]["messages"][0]["rule_id"] = 42
        changed, counts = compare()
        self.assertEqual(changed[0]["actual_fields"][0]["disposition"], "different")
        self.assertEqual(changed[1]["actual_fields"], out[1]["actual_fields"])
        self.assertEqual(counts["measured_actual_field_count"], 3)
        for malformed in (None, ["pear"], [{"rule_id": True}], [{"tags": None}]):
            rrow["actual"]["stages"][0]["messages"] = malformed
            invalid, counts = compare()
            self.assertEqual(invalid[0]["actual_fields"][0]["availability"], "unavailable")
            self.assertEqual(counts["measured_actual_field_count"], 2)
        # Deliberate measurement markers cannot be bypassed by a present value.
        rrow["actual"]["stages"][0]["messages"] = copy.deepcopy(labels)
        rrow["actual"]["stages"][0]["messages_availability"] = "unavailable"
        unavailable, counts = compare()
        self.assertEqual(unavailable[0]["actual_fields"][0]["disposition"], "invalid_or_missing")
        self.assertEqual(counts["measured_actual_field_count"], 2)
        del rrow["actual"]["stages"][0]["messages_availability"]
        del nrow["observation"]["stages"][0]["messages"]
        absent, counts = compare()
        self.assertEqual(absent[0]["actual_fields"][0]["availability"], "unavailable")
        self.assertNotIn("messages", absent[0]["native"]["record"]["observation"]["stages"][0])
        self.assertEqual(counts["measured_actual_field_count"], 2)

    def test_observed_rule_association_and_label_availability(self):
        n, r, d = records()
        ns, rs = n["observation"]["stages"][0], r["actual"]["stages"][0]
        ns["messages"] = [{"rule_id": 41, "tags": ["fruit:a", "fruit:b"]}]
        rs["messages"] = [{"rule_id": 41, "tags": ["fruit:a", "fruit:b"]}]
        out = project_pair(n, r, d, ["messages"])
        self.assertEqual(out["actual_fields"][0]["disposition"], "equal")
        rs["messages"][0]["rule_id"] = 42
        out = project_pair(n, r, d, ["messages"])
        self.assertEqual(out["actual_fields"][0]["disposition"], "different")
        self.assertEqual(out["actual_fields"][0]["native"][0]["rule_id"], 41)
        # Matching labels without observed IDs cannot establish the same rule.
        del ns["messages"][0]["rule_id"]
        del rs["messages"][0]["rule_id"]
        out = project_pair(n, r, d, ["messages"])
        self.assertEqual(out["actual_fields"][0]["disposition"], "invalid_or_missing")
        self.assertEqual(out["actual_fields"][0]["availability"], "unavailable")
        # Message order, duplicate tags and their multiplicity are measured data.
        rs["messages"] = [dict(rs["messages"][0]), {"rule_id": 43, "message": "second"}]
        ns["messages"] = [{"rule_id": 41, "tags": ["fruit:a", "fruit:a"]},
                          {"rule_id": 43, "message": "second"}]
        rs["messages"][0] = {"rule_id": 41, "tags": ["fruit:a"]}
        self.assertEqual(project_pair(n, r, d, ["messages"])['actual_fields'][0]['disposition'], "different")
        # A measured empty list is evidence, unlike absent or explicit null.
        ns["tags"], rs["tags"] = [], []
        self.assertEqual(project_pair(n, r, d, ["tags"])["actual_fields"][0]["disposition"], "equal")
        rs["tags"] = None
        self.assertEqual(project_pair(n, r, d, ["tags"])["actual_fields"][0]["disposition"], "invalid_or_missing")
        del rs["tags"]
        self.assertEqual(project_pair(n, r, d, ["tags"])["actual_fields"][0]["availability"], "unavailable")
    def test_strict_rust_binding_checks_source_occurrence_and_raw_observation(self):
        from stage_projection import adapt_rust_batch_strict, RUST_BATCH_SCHEMA
        case = {"label": "pear", "rules": ["none"]}
        manifest = {"producer_schema": RUST_BATCH_SCHEMA, "root": "/fruit",
                    "relative_path": "fruit.json", "source_sha256": "a" * 64,
                    "ordinal": 0, "stage_bindings": [{"source_index": 0,
                    "source_stage": "request_headers", "stage": "headers", "transaction": "tx"}]}
        row = {"root": "/fruit", "path": "fruit.json", "source_file_sha256": "a" * 64,
               "ordinal": 0, "original_record": case,
               "disposition": "all_phases_observed_incomplete",
               "observation": "accepted=true;stages=request_headers=continue|request_body=continue|response_headers=continue|response_body=continue|logging=continue",
               "stdout": "observed\taccepted=true;stages=request_headers=continue|request_body=continue|response_headers=continue|response_body=continue|logging=continue",
               "actual": {"kind": "acceptance", "stages": [{"stage": s, "result": "continue"} for s in ("request_headers", "request_body", "response_headers", "response_body", "logging")]}}
        good = adapt_rust_batch_strict(row, manifest, case)
        self.assertEqual(good["reliability"], "reliable")
        self.assertEqual(good["actual"]["stages"][0]["stage"], "headers")
        with self.assertRaisesRegex(ValueError, "source_case_mismatch"):
            adapt_rust_batch_strict(row, manifest, {**case, "label": "plum"})
        detached = {**row, "original_record": {**case, "label": "plum"}}
        with self.assertRaisesRegex(ValueError, "source_case_mismatch"):
            adapt_rust_batch_strict(detached, manifest, case)
        mismatch = {**row, "stdout": "observed\t"}
        self.assertEqual(adapt_rust_batch_strict(mismatch, manifest, case)["raw_observation_state"], "malformed")
        missing = {k: v for k, v in row.items() if k != "stdout"}
        missing.pop("observation")
        self.assertEqual(adapt_rust_batch_strict(missing, manifest, case)["raw_observation_state"], "missing")
        empty = {**row, "observation": "", "stdout": "observed\t"}
        self.assertEqual(adapt_rust_batch_strict(empty, manifest, case)["reliability"], "unreliable")
        from run_rust_batch import parse_observation
        synchronized_diagnostic = {**empty, "actual": parse_observation("")}
        rejected = adapt_rust_batch_strict(synchronized_diagnostic, manifest, case)
        self.assertEqual(rejected["raw_observation_state"], "malformed")
        self.assertEqual(rejected["reliability"], "unreliable")
        self.assertEqual(rejected["actual"], {"stages": []})

    def test_malformed_list_items_rejected_symmetrically(self):
        from stage_projection import project_pair
        from inventory_report import assemble_summary
        for field, malformed in (("tags", ["pear", 7]),
                                 ("messages", [{"message": "pear"}, {"message": 7}])):
            for bad_side in ("native", "rust"):
                n, r, d = records()
                n["observation"]["stages"][0].update(tags=["pear"], messages=[{"message": "pear"}])
                r["actual"]["stages"][0].update(tags=["pear"], messages=[{"message": "pear"}])
                row = n if bad_side == "native" else r
                section = "observation" if bad_side == "native" else "actual"
                row[section]["stages"][0][field] = malformed
                out = project_pair(n, r, d, [field])
                self.assertEqual(out["actual_fields"][0]["disposition"], "invalid_or_missing")
                summary = assemble_summary({}, [out], {}, {}, [], [], [])
                self.assertEqual(summary["measured_actual_field_count"], 0)
                # A malformed field does not suppress a valid neighboring measure.
                out = project_pair(n, r, d, [field, "status"])
                self.assertEqual(out["actual_fields"][1]["disposition"], "equal")
                self.assertEqual(assemble_summary({}, [out], {}, {}, [], [], [])[
                    "measured_actual_field_count"], 1)

    def test_supplied_rust_retained_message_fields_are_not_dropped(self):
        from stage_projection import adapt_rust_batch, RUST_BATCH_SCHEMA
        message = {"text": "ordinary fruit text", "logdata": "pear detail",
                   "tags": ["fruit:a", "fruit:b"]}
        row = {"root": "/synthetic", "path": "fruit.json", "source_file_sha256": "a" * 64,
               "ordinal": 0, "disposition": "all_phases_observed_incomplete",
               "actual": {"stages": [{"stage": "request_headers", "result": "continue",
                                      "outcome": "continue", "host_effect": "continue",
                                      "message_count": 1, "message": message["text"],
                                      "logdata": message["logdata"], "tags": message["tags"]}]}}
        binding = {"producer_schema": RUST_BATCH_SCHEMA, "root": "/synthetic",
                   "relative_path": "fruit.json", "source_sha256": "a" * 64, "ordinal": 0,
                   "stage_bindings": [{"source_index": 0, "source_stage": "request_headers",
                                       "stage": "headers", "transaction": "tx"}]}
        projected = adapt_rust_batch(row, binding)["actual"]["stages"][0]
        self.assertEqual([projected[k] for k in ("outcome", "host_effect", "message_count", "message", "logdata", "tags")],
                         ["continue", "continue", 1, message["text"], message["logdata"], message["tags"]])
        self.assertNotIn("message", adapt_rust_batch({**row, "actual": {"stages": [{"stage": "request_headers", "result": "continue"}]}}, binding)["actual"]["stages"][0])

    def test_na_requires_positive_bound_evidence_on_both_channels(self):
        n, r, d = records()
        # Known-but-absent applicability evidence remains unavailable; unknown
        # mappings remain unknown regardless of any producer marker.
        out = project_pair(n, r, d, ["message_count", "future_field"])
        self.assertEqual([x["availability"] for x in out["actual_fields"]],
                         ["unavailable", "unknown_mapping"])
        n["observation"]["stages"][0]["not_applicable_fields"] = ["message_count"]
        r["actual"]["stages"][0]["not_applicable_fields"] = ["message_count"]
        out = project_pair(n, r, d, ["message_count"])
        self.assertEqual(out["actual_fields"][0]["availability"], "not_applicable")
        self.assertEqual(out["actual_fields"][0]["disposition"], "not_applicable")
        del r["actual"]["stages"][0]["not_applicable_fields"]
        out = project_pair(n, r, d, ["message_count"])
        self.assertEqual(out["actual_fields"][0]["availability"], "unavailable")

    def test_real_locked_rust_batch_projects_typed_phase_action(self):
        """Run the producer on a fixed local fixture, then bind its real rows."""
        import json
        import subprocess
        import tempfile
        from stage_projection import adapt_rust_batch, RUST_BATCH_SCHEMA
        from pathlib import Path

        here = Path(__file__).resolve().parent
        cases = [
            {"title": "synthetic POST intervention", "rules": ["SecRuleEngine On",
             'SecRule REQUEST_METHOD "@streq POST" "id:99101,phase:1,deny,status:418"'],
             "request": {"method": "POST", "uri": "/fruit/pear", "headers": {}}, "response": {"status": 204}},
            {"title": "synthetic GET Continue", "rules": ["SecRuleEngine On",
             'SecRule REQUEST_METHOD "@streq POST" "id:99101,phase:1,deny,status:418"'],
             "request": {"method": "GET", "uri": "/fruit/pear", "headers": {}}, "response": {"status": 204}},
        ]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            fixture = root / "fruit.json"
            fixture.write_text(json.dumps(cases), encoding="utf-8")
            run = subprocess.run(["python3", str(here / "run_rust_batch.py"), str(root)],
                                 text=True, capture_output=True, check=False)
            self.assertEqual(run.returncode, 0, run.stderr)
            rows = [json.loads(line) for line in run.stdout.splitlines()
                    if line and not json.loads(line).get("summary")]
            self.assertEqual(len(rows), 2, run.stdout)
            digest = rows[0]["source_file_sha256"]
            self.assertEqual(rows[1]["source_file_sha256"], digest)
            projected = []
            for ordinal, row in enumerate(rows):
                binding = {"producer_schema": RUST_BATCH_SCHEMA, "suite": "synthetic-fruit",
                           "revision": "local", "base": "rust", "root": str(root),
                           "relative_path": "fruit.json", "source_sha256": digest,
                           "ordinal": ordinal, "raw_reference": f"fruit.json:{ordinal + 1}",
                           "stage_bindings": [{"source_index": 0, "source_stage": "request_headers",
                                               "stage": "request_headers", "transaction": f"tx{ordinal}"}]}
                projected.append(adapt_rust_batch(row, binding))
            self.assertEqual(projected[0]["actual"]["stages"][0]["status"], 418)
            self.assertEqual(projected[0]["actual"]["stages"][0].get("status"), 418, repr(rows[0].get("actual")))
            self.assertNotIn("status", projected[1]["actual"]["stages"][0])
            self.assertEqual(projected[1]["actual"]["stages"][0]["original"]["result"], "continue")
            self.assertEqual([row["reliability"] for row in projected], ["reliable", "reliable"])
            rejected = dict(rows[0], disposition="rust_rejected",
                            actual={"kind": "load_rejection", "attempted": "load"})
            rejected_view = adapt_rust_batch(rejected, {**binding, "ordinal": 0})
            self.assertEqual(rejected_view["reliability"], "unreliable")
            self.assertNotIn("status", rejected_view["actual"]["stages"][0])
            launch_failed = dict(rows[0], disposition="adapter_error", actual={"kind": "not_available"})
            failed_view = adapt_rust_batch(launch_failed, {**binding, "ordinal": 0})
            self.assertEqual(failed_view["reliability"], "unreliable")
            self.assertNotIn("status", failed_view["actual"]["stages"][0])

    def test_pair_and_preserve_references(self):
        n, r, d = records()
        out = project_pair(n, r, d, ["status"])
        self.assertTrue(out["mapping"]["one_to_one"])
        self.assertEqual(out["native"]["raw_reference"], "native-ref")
        self.assertEqual(out["rust"]["original"], r["original"])

    def test_duplicate_stage_is_not_selected(self):
        n, r, d = records()
        n["observation"]["stages"].append(dict(n["observation"]["stages"][0]))
        self.assertEqual(project_pair(n, r, d, ["status"])["mapping"]["reliability"], "unavailable_or_unreliable")

    def test_repeated_labels_are_ambiguous_even_with_positions(self):
        n, r, d = records()
        n["observation"]["stages"].append({"stage": "headers", "transaction": "txn-1", "status": "banana"})
        r["actual"]["stages"].append({"stage": "headers", "transaction": "txn-1", "status": "banana"})
        self.assertFalse(project_pair(n, r, d, ["status"])["mapping"]["one_to_one"])
        d["bindings"]["native"]["source_index"] = 0
        d["bindings"]["rust"]["source_index"] = 0
        out = project_pair(n, r, d, ["status"])
        self.assertTrue(out["mapping"]["one_to_one"])
        self.assertEqual(out["actual_fields"][0]["native"], "apple")
        # An explicit index remains useful for an unambiguous producer row.
        n, r, d = records()
        n["observation"]["stages"].append({"stage": "response", "transaction": "txn-1", "status": "banana"})
        r["actual"]["stages"].append({"stage": "response", "transaction": "txn-1", "status": "banana"})
        d["bindings"]["native"]["source_index"] = 0
        d["bindings"]["rust"]["source_index"] = 0
        out = project_pair(n, r, d, ["status"])
        self.assertTrue(out["mapping"]["one_to_one"])
        self.assertEqual(out["actual_fields"][0]["disposition"], "equal")
        # Repeated invocations with the same stage/transaction labels remain
        # distinct when the hand-authored producer binding names each position.
        n, r, d = records("apple", "apple")
        n["observation"]["stages"].append({"stage": "headers", "transaction": "txn-1", "status": "banana"})
        r["actual"]["stages"].append({"stage": "headers", "transaction": "txn-1", "status": "banana"})
        d["bindings"]["native"]["source_index"] = 1
        d["bindings"]["rust"]["source_index"] = 1
        out = project_pair(n, r, d, ["status"])
        self.assertTrue(out["mapping"]["one_to_one"])
        self.assertEqual(out["actual_fields"][0]["native"], "banana")
        self.assertEqual(out["actual_fields"][0]["disposition"], "equal")
        d["bindings"]["native"]["source_index"] = 0
        out = project_pair(n, r, d, ["status"])
        self.assertTrue(out["mapping"]["one_to_one"])
        self.assertEqual(out["actual_fields"][0]["native"], "apple")
        d["bindings"]["native"]["source_index"] = 1
        d["bindings"]["rust"]["source_index"] = 0
        out = project_pair(n, r, d, ["status"])
        self.assertTrue(out["mapping"]["one_to_one"])
        self.assertEqual(out["actual_fields"][0]["disposition"], "different")
        d["bindings"]["native"]["source_index"] = 8
        self.assertFalse(project_pair(n, r, d, ["status"])["mapping"]["one_to_one"])

    def test_orphan_mismatch_missing_and_unreliable(self):
        n, r, d = records()
        n["source_sha256"] = "orphan"
        self.assertFalse(project_pair(n, r, d, ["status"])["mapping"]["one_to_one"])
        n, r, d = records(); d["ordinal"] = 1
        self.assertFalse(project_pair(n, r, d, ["status"])["mapping"]["one_to_one"])
        n, r, d = records(); n["observation"]["stages"] = []
        self.assertFalse(project_pair(n, r, d, ["status"])["mapping"]["one_to_one"])
        n, r, d = records(); r["reliability"] = "unreliable"
        self.assertEqual(project_pair(n, r, d, ["status"])["actual_fields"][0]["disposition"], "not_comparable")

    def test_assertions_do_not_substitute_for_actuals(self):
        n, r, d = records("apple", "banana")
        self.assertEqual(n["assertion"], r["assertion"])
        self.assertEqual(project_pair(n, r, d, ["status"])["actual_fields"][0]["disposition"], "different")

    def test_failed_assertions_and_equal_actuals_stay_separate(self):
        n, r, d = records("apple", "apple", ("fail", "fail"))
        out = project_pair(n, r, d, ["status"])
        self.assertEqual(out["native"]["assertion"], "fail")
        self.assertEqual(out["actual_fields"][0]["disposition"], "equal")

    def test_status_999_is_accepted_at_producer_and_comparison_boundary(self):
        n, r, d = records(999, 999)
        self.assertEqual(project_pair(n, r, d, ["status"])["actual_fields"][0]["disposition"], "equal")

    def test_two_failed_assertions_do_not_hide_different_actuals(self):
        # Both harnesses can fail their own expectation while observing distinct
        # ordinary host results.  Never turn matching assertion labels into a
        # behavioral match.
        n, r, d = records(451, 452, ("failed", "failed"))
        out = project_pair(n, r, d, ["status"])
        self.assertEqual(out["native"]["assertion"], "failed")
        self.assertEqual(out["rust"]["assertion"], "failed")
        self.assertEqual(out["actual_fields"][0]["disposition"], "different")

    def test_duplicate_basenames_are_distinct_by_root_path_and_digest(self):
        n, r, d = records()
        sibling = dict(r)
        sibling["relative_path"] = "nested/pear.json"
        sibling["source_sha256"] = "f" * 64
        # The declared source remains the exact original; a same-basename row
        # from another path/digest must not substitute for its observation.
        out = project_pair(n, sibling, d, ["status"])
        self.assertFalse(out["mapping"]["one_to_one"])
        self.assertEqual(out["actual_fields"][0]["disposition"], "not_comparable")

    def test_multi_row_same_basename_candidates_require_exact_identity(self):
        # A candidate inventory contains both same-basename files. Pairing may
        # not take the first basename match (or use an unrelated candidate's
        # apparently matching actual status) when the declared path/hash point
        # to the other row. The later exact candidate must remain selectable.
        n, r, d = records(451, 452)
        sibling_native, sibling_rust, sibling_d = records(451, 451)
        sibling_native["relative_path"] = "nested/pear.json"
        sibling_rust["relative_path"] = "nested/pear.json"
        sibling_native["source_sha256"] = "b" * 64
        sibling_rust["source_sha256"] = "b" * 64
        # Simulate a manifest-backed inventory in encounter order: basename
        # collision first, then the intended row. A naïve basename join would
        # compare the wrong actuals (and could incorrectly report equality).
        inventory = [sibling_rust, r]
        wanted = next((row for row in inventory
                       if row["relative_path"] == d["relative_path"]
                       and row["source_sha256"] == d["source_sha256"]
                       and row["ordinal"] == d["ordinal"]), None)
        self.assertIs(wanted, r)
        self.assertEqual(Path(sibling_rust["relative_path"]).name,
                         Path(wanted["relative_path"]).name)
        out = project_pair(n, wanted, d, ["status"])
        self.assertTrue(out["mapping"]["one_to_one"])
        self.assertEqual(out["actual_fields"][0]["native"], 451)
        self.assertEqual(out["actual_fields"][0]["rust"], 452)
        self.assertEqual(out["actual_fields"][0]["disposition"], "different")
        # If only the wrong basename candidate exists, fail closed, not equal.
        out = project_pair(n, sibling_rust, d, ["status"])
        self.assertFalse(out["mapping"]["one_to_one"])
        self.assertEqual(out["actual_fields"][0]["disposition"], "not_comparable")

    def test_bool_is_not_integer(self):
        n, r, d = records(True, "apple")
        self.assertEqual(project_pair(n, r, d, ["status"])["actual_fields"][0]["disposition"], "invalid_or_missing")

    def test_record_ordinal_bool_cannot_forge_identity(self):
        for side in ("native", "rust", "both"):
            n, r, d = records()
            if side in ("native", "both"):
                n["ordinal"] = True
            if side in ("rust", "both"):
                r["ordinal"] = True
            out = project_pair(n, r, d, ["status"])
            self.assertFalse(out["mapping"]["one_to_one"], side)
            self.assertEqual(out["mapping"]["reliability"], "unavailable_or_unreliable", side)
            self.assertEqual(out["actual_fields"][0]["disposition"], "not_comparable", side)

    def test_record_identity_attributes_require_exact_types(self):
        for key, invalid in (("suite", 1), ("revision", True), ("root", None),
                             ("relative_path", 0), ("source_sha256", True), ("base", []),
                             ("ordinal", False)):
            n, r, d = records()
            n[key] = invalid
            out = project_pair(n, r, d, ["status"])
            self.assertFalse(out["mapping"]["one_to_one"], key)
            self.assertEqual(out["actual_fields"][0]["disposition"], "not_comparable", key)

    def test_invalid_identity_types_and_paths_fail_closed(self):
        for key, value in (("ordinal", True), ("source_sha256", "abc"), ("relative_path", "../pear.json"),
                           ("suite", ""), ("stage", 1), ("transaction", None)):
            n, r, d = records(); d[key] = value
            out = project_pair(n, r, d, ["status"])
            self.assertFalse(out["mapping"]["one_to_one"], key)
            self.assertEqual(out["mapping"]["reliability"], "unavailable_or_unreliable", key)

    def test_equal_assertions_and_missing_field_do_not_certify_actuals(self):
        n, r, d = records()
        del n["observation"]["stages"][0]["status"]
        self.assertEqual(n["assertion"], r["assertion"])
        out = project_pair(n, r, d, ["status"])
        self.assertEqual(out["actual_fields"][0]["disposition"], "invalid_or_missing")

    def test_invalid_fields_schema_rejected(self):
        n, r, d = records()
        for fields in ([], ["status", "status"], [True]):
            with self.assertRaises(ValueError):
                project_pair(n, r, d, fields)
        self.assertEqual(project_pair(n, r, d, ["host_status"])["actual_fields"][0]["availability"], "unknown_mapping")

    def test_same_type_values_outside_closed_schema_are_not_passes(self):
        n, r, d = records("unexpected", "unexpected")
        self.assertEqual(project_pair(n, r, d, ["status"])["actual_fields"][0]["disposition"], "invalid_or_missing")


if __name__ == "__main__":
    unittest.main()

class NativeProducerAdapterTests(unittest.TestCase):
    def test_malformed_extra_duplicate_or_inconsistent_lifecycle_is_unreliable(self):
        from stage_projection import adapt_native_batch, NATIVE_BATCH_SCHEMA
        base = {"source_root": "/fixtures", "relative_path": "x.json", "source_sha256": "a" * 64,
                "ordinal": 0, "execution": "child_result_valid", "child_exit_code": 0,
                "observation": {"stages": [], "phase_calls": phase_call_ledger()}}
        manifest = {"producer_schema": NATIVE_BATCH_SCHEMA, "source_root": "/fixtures",
                    "relative_path": "x.json", "source_sha256": "a" * 64, "ordinal": 0,
                    "stage_bindings": []}
        variants = []
        variants.append(base["observation"]["phase_calls"] + [None])
        duplicate = phase_call_ledger()
        duplicate[1] = dict(duplicate[0])
        variants.append(duplicate)
        inconsistent = phase_call_ledger()
        inconsistent[0]["return_code_availability"] = "unavailable"
        variants.append(inconsistent)
        for ledger in variants:
            record = {**base, "observation": {**base["observation"], "phase_calls": ledger}}
            self.assertEqual(adapt_native_batch(record, manifest)["reliability"], "unreliable")

    def test_manifest_attested_run_batch_shape_projects_only_bound_stage(self):
        from stage_projection import adapt_native_batch, NATIVE_BATCH_SCHEMA
        record = {"source_root":"/fixtures", "relative_path":"x.json", "source_sha256":"a"*64,
                  "ordinal":0, "status":"observed", "execution":"child_result_valid", "child_exit_code":0,
                  "http_assertion":"mismatch", "observation":{"stages":[{"stage":"request_headers","status":451,"intervention":True}], "phase_calls":phase_call_ledger()}}
        manifest = {"producer_schema":NATIVE_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r1",
                    "base":"native", "raw_reference":"source:0", "source_root":"/fixtures",
                    "relative_path":"x.json", "source_sha256":"a"*64, "ordinal":0,
                    "stage_bindings":[{"source_index":0,"source_stage":"request_headers","stage":"headers","transaction":"txn-1"}]}
        projected = adapt_native_batch(record, manifest)
        self.assertEqual(projected["observation"]["stages"][0]["status"], 451)
        self.assertEqual(projected["original"], record)
        self.assertEqual(projected["assertion"], "mismatch")
        record["observation"]["stages"] = []
        self.assertNotIn("status", adapt_native_batch(record, manifest)["observation"]["stages"][0])

    def test_unmatched_native_stage_binding_cannot_be_reliable(self):
        from stage_projection import adapt_native_batch, NATIVE_BATCH_SCHEMA

        def inputs(stages, bindings):
            record = {"source_root": "/fixtures", "relative_path": "x.json", "source_sha256": "a" * 64,
                      "ordinal": 0, "execution": "child_result_valid", "child_exit_code": 0,
                      "observation": {"stages": stages, "phase_calls": phase_call_ledger()}}
            manifest = {"producer_schema": NATIVE_BATCH_SCHEMA, "suite": "synthetic", "revision": "r1",
                        "base": "native", "source_root": "/fixtures", "relative_path": "x.json",
                        "source_sha256": "a" * 64, "ordinal": 0, "stage_bindings": bindings}
            return record, manifest

        binding = {"source_index": 0, "source_stage": "request_headers", "stage": "headers", "transaction": "t"}
        sibling = {"source_index": 1, "source_stage": "response_headers", "stage": "response", "transaction": "t"}
        cases = [([], [binding]),
                 ([{"stage": "response_headers", "status": 451, "intervention": True}], [binding]),
                 ([{"stage": "response_headers"}, {"stage": "request_headers", "status": 452, "intervention": True}], [binding]),
                 ([{"stage": "response_headers", "status": 451, "intervention": True}], [binding, sibling])]
        for stages, bindings in cases:
            with self.subTest(stages=stages, bindings=bindings):
                record, manifest = inputs(stages, bindings)
                projected = adapt_native_batch(record, manifest)
                self.assertEqual(projected["reliability"], "unreliable")
                self.assertEqual(projected["original"], record)
                self.assertEqual(projected["actual"]["stages"][0]["stage"], "headers")
                if len(bindings) > 1:
                    self.assertEqual(projected["actual"]["stages"][1]["stage"], "response")

        record, manifest = inputs([{"stage": "request_headers", "status": 451, "intervention": True}], [binding])
        control = adapt_native_batch(record, manifest)
        self.assertEqual(control["reliability"], "reliable")
        self.assertEqual(control["actual"]["stages"][0]["status"], 451)

    def test_present_native_phase_without_status_preserves_omission(self):
        from stage_projection import adapt_native_batch, NATIVE_BATCH_SCHEMA
        record = {"source_root":"/fixtures", "relative_path":"x.json", "source_sha256":"a"*64,
                  "ordinal":0, "execution":"child_result_valid", "child_exit_code":0,
                  "observation":{"stages":[{"stage":"request_headers","result":"continue","status":0,"intervention":False}], "phase_calls":phase_call_ledger()}}
        manifest = {"producer_schema":NATIVE_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r1",
                    "base":"native", "source_root":"/fixtures", "relative_path":"x.json",
                    "source_sha256":"a"*64, "ordinal":0,
                    "stage_bindings":[{"source_index":0,"source_stage":"request_headers",
                                        "source_stage":"request_headers","stage":"headers","transaction":"txn-1"}]}
        item = adapt_native_batch(record, manifest)["actual"]["stages"][0]
        self.assertNotIn("status", item)
        self.assertEqual(item["original"]["status"], 0)

    def test_native_intervention_status_requires_strict_valid_integer(self):
        from stage_projection import adapt_native_batch, NATIVE_BATCH_SCHEMA

        def fixture(status_marker="present", status=451, intervention=True):
            stage = {"stage": "request_headers", "intervention": intervention}
            if status_marker == "present":
                stage["status"] = status
            record = {"source_root": "/fixtures", "relative_path": "x.json", "source_sha256": "a" * 64,
                      "ordinal": 0, "execution": "child_result_valid", "child_exit_code": 0,
                      "observation": {"stages": [stage,
                          {"stage": "request_body", "intervention": True, "status": 204}],
                          "phase_calls": phase_call_ledger()}}
            manifest = {"producer_schema": NATIVE_BATCH_SCHEMA, "suite": "synthetic", "revision": "r1",
                        "base": "native", "source_root": "/fixtures", "relative_path": "x.json",
                        "source_sha256": "a" * 64, "ordinal": 0,
                        "stage_bindings": [
                            {"source_index": 0, "source_stage": "request_headers", "stage": "headers", "transaction": "bad"},
                            {"source_index": 1, "source_stage": "request_body", "stage": "body", "transaction": "sibling"}]}
            return record, manifest

        for marker, value in (("present", "451"), ("present", True), ("missing", None),
                              ("present", None), ("present", 99), ("present", 1000)):
            with self.subTest(status=value, marker=marker):
                record, manifest = fixture(marker, value)
                projected = adapt_native_batch(record, manifest)
                self.assertEqual(projected["reliability"], "unreliable")
                self.assertNotIn("status", projected["actual"]["stages"][0])
                self.assertEqual(projected["actual"]["stages"][0]["original"], record["observation"]["stages"][0])
                self.assertEqual(projected["actual"]["stages"][1]["status"], 204)
                self.assertEqual(projected["original"], record)
                if marker == "present" and value == "451":
                    rust = {**projected, "reliability": "reliable", "actual": {"stages": [
                        {"stage": "headers", "transaction": "bad", "status": 451}]}}
                    declaration = {key: projected[key] for key in IDENTITY if key not in ("stage", "transaction")}
                    declaration.update(stage="headers", transaction="bad")
                    declaration["bindings"] = {side: {"ordinal": 0, "stage": "headers", "transaction": "bad"}
                                               for side in ("native", "rust")}
                    paired = project_pair(projected, rust, declaration, ["status"])
                    self.assertEqual(paired["mapping"]["reliability"], "unavailable_or_unreliable")
                    self.assertEqual(paired["actual_fields"][0]["disposition"], "not_comparable")

        for boundary in (100, 999):
            with self.subTest(valid_boundary=boundary):
                record, manifest = fixture(status=boundary)
                projected = adapt_native_batch(record, manifest)
                self.assertEqual(projected["reliability"], "reliable")
                self.assertEqual(projected["actual"]["stages"][0]["status"], boundary)
                self.assertEqual(projected["actual"]["stages"][1]["status"], 204)

        # Non-intervention zero is an FFI success code, not an HTTP status.
        record, manifest = fixture(status=0, intervention=False)
        projected = adapt_native_batch(record, manifest)
        self.assertEqual(projected["reliability"], "reliable")
        self.assertNotIn("status", projected["actual"]["stages"][0])
        self.assertEqual(projected["actual"]["stages"][1]["status"], 204)

    def test_native_ffi_zero_is_not_http_status_and_stage_binding_is_explicit(self):
        from stage_projection import adapt_native_batch, NATIVE_BATCH_SCHEMA
        record = {"source_root":"/fixtures", "relative_path":"x.json", "source_sha256":"a"*64,
                  "ordinal":0, "execution":"child_result_valid", "child_exit_code":0,
                  "observation":{"stages":[{"stage":"request_headers", "status":0,
                                                "return_code":0, "intervention":False}],
                                 "phase_calls":phase_call_ledger()}}
        manifest = {"producer_schema":NATIVE_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r1",
                    "base":"native", "source_root":"/fixtures", "relative_path":"x.json",
                    "source_sha256":"a"*64, "ordinal":0,
                    "stage_bindings":[{"source_index":0,"source_stage":"request_headers",
                                        "stage":"headers","transaction":"txn-1"}]}
        projected = adapt_native_batch(record, manifest)
        self.assertNotIn("status", projected["actual"]["stages"][0])
        self.assertEqual(projected["reliability"], "reliable")
        manifest["stage_bindings"][0].pop("source_stage")
        with self.assertRaisesRegex(ValueError, "invalid_native_stage_binding"):
            adapt_native_batch(record, manifest)


class RustProducerAdapterTests(unittest.TestCase):
    def test_in_memory_batch_composition_retains_nested_messages_and_fails_closed(self):
        from stage_projection import (adapt_rust_batch, adapt_native_batch,
                                      RUST_BATCH_SCHEMA, NATIVE_BATCH_SCHEMA)
        digest = "9" * 64
        native_messages = [{"message": "apple text", "logdata": "a=1", "tags": ["x", "x"]},
                           {"message": "second"}]
        rust_messages = [{"message": "apple text", "logdata": "a=1", "tags": ["x", "x"]},
                         {"message": "second"}]
        nrec = {"source_root": "/fruit", "relative_path": "pass/log.json", "source_sha256": digest,
                "ordinal": 0, "execution": "child_result_valid", "child_exit_code": 0,
                "observation": {"stages": [{"stage": "logging"}], "phase_calls": phase_call_ledger()}}
        rrec = {"root": "/fruit", "path": "pass/log.json", "source_file_sha256": digest,
                "ordinal": 0, "disposition": "all_phases_observed_incomplete",
                "actual": {"stages": [{"stage": "logging", "outcome": "pass",
                    "host_effect": "continued", "message_count": 2, "message": "apple text",
                    "logdata": "a=1", "tags": ["x", "x"], "messages": rust_messages}]}}
        def manifest(schema, native=False):
            common = {"producer_schema": schema, "suite": "synthetic-fruit", "revision": "r1",
                "base": "paired", "raw_reference": "hand-authored", "relative_path": "pass/log.json",
                "source_sha256": digest, "ordinal": 0,
                "stage_bindings": [{"source_index": 0, "source_stage": "logging", "stage": "log", "transaction": "fruit-tx"}]}
            common.update({"source_root": "/fruit"} if native else {"root": "/fruit"})
            return common
        n = adapt_native_batch(nrec, manifest(NATIVE_BATCH_SCHEMA, True))
        r = adapt_rust_batch(rrec, manifest(RUST_BATCH_SCHEMA))
        declaration = dict(zip(IDENTITY, ("synthetic-fruit", "r1", "/fruit", "pass/log.json", digest,
                                           0, "paired", "log", "fruit-tx")))
        declaration["bindings"] = {side: {"ordinal": 0, "stage": "log", "transaction": "fruit-tx"}
                                    for side in ("native", "rust")}
        fields = ["outcome", "host_effect", "message_count", "message", "logdata", "tags", "messages"]
        paired = project_pair(n, r, declaration, fields)
        self.assertEqual([x["availability"] for x in paired["actual_fields"]], ["unavailable"] * len(fields))
        self.assertEqual([r["actual"]["stages"][0][f] for f in fields],
                         ["pass", "continued", 2, "apple text", "a=1", ["x", "x"], native_messages])
        self.assertEqual(paired["expected_assertions"]["disposition"], "retained_independently")
        # Edge: repeated occurrences are not guessed/uniqued; an explicit source index
        # continues to select the measured occurrence, while absent fields stay absent.
        rrec["actual"]["stages"].append(dict(rrec["actual"]["stages"][0]))
        self.assertEqual(project_pair(n, adapt_rust_batch(rrec, manifest(RUST_BATCH_SCHEMA)),
                                      declaration, ["messages"])["actual_fields"][0]["availability"], "unavailable")
        del rrec["actual"]["stages"][0]["messages"]
        self.assertEqual(project_pair(n, adapt_rust_batch(rrec, manifest(RUST_BATCH_SCHEMA)),
                                      declaration, ["messages"])["actual_fields"][0]["availability"], "unavailable")
        rrec["actual"]["stages"][0]["messages"] = [{"message": 4}]
        self.assertEqual(project_pair(n, adapt_rust_batch(rrec, manifest(RUST_BATCH_SCHEMA)),
                                      declaration, ["messages"])["actual_fields"][0]["disposition"], "invalid_or_missing")
        rrec["actual"]["stages"][0]["messages"] = [{"message": "different"}]
        changed = project_pair(n, adapt_rust_batch(rrec, manifest(RUST_BATCH_SCHEMA)),
                               declaration, ["messages"])["actual_fields"][0]
        self.assertEqual(changed["disposition"], "invalid_or_missing")
        self.assertEqual(changed["rust"], [{"message": "different"}])

    def test_typed_actions_project_status_but_continue_never_does(self):
        from stage_projection import adapt_rust_batch, RUST_BATCH_SCHEMA
        record = {"root":"/fixtures", "path":"fruit.json", "source_file_sha256":"c"*64,
                  "ordinal":0, "disposition":"all_phases_observed_incomplete",
                  "actual":{"stages":[{"stage":"request_headers", "result":"redirect(status=302;rule_id=4;path_hex=2f66727569742f6170706c65)"},
                                     {"stage":"request_body", "result":"continue"}]}}
        manifest = {"producer_schema":RUST_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r1", "base":"rust",
                    "root":"/fixtures", "relative_path":"fruit.json", "source_sha256":"c"*64, "ordinal":0,
                    "stage_bindings":[{"source_index":0,"source_stage":"request_headers","stage":"headers","transaction":"t"},
                                       {"source_index":1,"source_stage":"request_body","stage":"body","transaction":"t"}]}
        out = adapt_rust_batch(record, manifest)["actual"]["stages"]
        self.assertEqual(out[0]["status"], 302)
        self.assertNotIn("status", out[1])
        record["disposition"] = "rust_rejected"
        self.assertEqual(adapt_rust_batch(record, manifest)["reliability"], "unreliable")

    def test_manifest_bound_rust_batch_projection_retains_source_and_skips(self):
        from stage_projection import adapt_rust_batch, RUST_BATCH_SCHEMA
        record = {"root": "/fixtures", "path": "fruit.json", "source_file_sha256": "b"*64,
                  "ordinal": 2, "disposition": "all_phases_observed_incomplete",
                  "original_record": {"expected": {"http_code": 403}},
                  "assertions": [{"disposition": "mismatched"}],
                  "actual": {"stages": [{"stage": "request_headers", "result": "deny", "status": 403},
                                         {"stage": "request_body", "result": "continue"}]}}
        manifest = {"producer_schema": RUST_BATCH_SCHEMA, "suite": "synthetic-fruit", "revision": "r2",
                    "base": "rust", "raw_reference": "fruit.json:2", "root": "/fixtures",
                    "relative_path": "fruit.json", "source_sha256": "b"*64, "ordinal": 2,
                    "stage_bindings": [{"source_index": 1, "source_stage": "request_body", "stage": "body", "transaction": "t"},
                                       {"source_index": 4, "source_stage": "logging", "stage": "log", "transaction": "t"}]}
        out = adapt_rust_batch(record, manifest)
        self.assertEqual(out["observation"]["stages"][0]["original"]["result"], "continue")
        self.assertNotIn("status", out["observation"]["stages"][0])
        self.assertNotIn("status", out["observation"]["stages"][1])
        self.assertEqual(out["original"], record)
        self.assertEqual(out["assertion"], record["assertions"])

    def test_producer_to_projection_real_rust_shape_detects_changed_status(self):
        from stage_projection import adapt_rust_batch, adapt_native_batch, RUST_BATCH_SCHEMA, NATIVE_BATCH_SCHEMA
        nrec = {"source_root":"/fixtures", "relative_path":"x.json", "source_sha256":"d"*64,
                "ordinal":0, "execution":"child_result_valid", "child_exit_code":0,
                "http_assertion":"failed", "observation":{"stages":[{"stage":"request_headers","status":451,"intervention":True}],"phase_calls":phase_call_ledger()}}
        nman = {"producer_schema":NATIVE_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r1", "base":"n",
                "raw_reference":"n:0", "source_root":"/fixtures", "relative_path":"x.json", "source_sha256":"d"*64,
                "ordinal":0, "stage_bindings":[{"source_index":0,"source_stage":"request_headers","stage":"headers","transaction":"t"}]}
        rrec = {"root":"/fixtures", "path":"x.json", "source_file_sha256":"d"*64, "ordinal":0,
                "disposition":"all_phases_observed_incomplete", "assertions":[{"disposition":"failed"}],
                "actual":{"stages":[{"stage":"request_headers","status":452}]}}
        rman = {"producer_schema":RUST_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r1", "base":"r",
                "raw_reference":"r:0", "base":"n", "root":"/fixtures", "relative_path":"x.json", "source_sha256":"d"*64,
                "ordinal":0,"stage_bindings":[{"source_index":0,"source_stage":"request_headers","stage":"headers","transaction":"t"}]}
        n, r = adapt_native_batch(nrec,nman), adapt_rust_batch(rrec,rman)
        decl = dict(zip(IDENTITY, ("synthetic-fruit","r1","/fixtures","x.json","d"*64,0,"n","headers","t")))
        decl["bindings"]={"native":{"ordinal":0,"stage":"headers","transaction":"t"},
                          "rust":{"ordinal":0,"stage":"headers","transaction":"t"}}
        out=project_pair(n,r,decl,["status"])
        self.assertEqual(out["mapping"]["reliability"],"reliable")
        self.assertEqual(out["actual_fields"][0],{"field":"status","native":451,"rust":452,"disposition":"different","availability":"measured"})
        self.assertEqual(out["native"]["assertion"],"failed")
        self.assertEqual(out["rust"]["assertion"],[{"disposition":"failed"}])

    def test_both_batch_producers_keep_expected_and_actual_verdicts_out_of_measurements(self):
        from stage_projection import adapt_rust_batch, adapt_native_batch, RUST_BATCH_SCHEMA, NATIVE_BATCH_SCHEMA
        nrec = {"source_root":"/synthetic", "relative_path":"fruit.json", "source_sha256":"a"*64,
                "ordinal":0, "execution":"child_result_valid", "child_exit_code":0,
                "http_assertion":{"disposition":"mismatch","actual":451},
                "expected_assertions":{"status":{"expected":452,"disposition":"mismatch"}},
                "assertions":{"status":{"actual":451,"disposition":"mismatch"}},
                "observation":{"stages":[{"stage":"request_headers","status":451,"intervention":True}],"phase_calls":phase_call_ledger()}}
        nman={"producer_schema":NATIVE_BATCH_SCHEMA,"suite":"synthetic-fruit","revision":"r1","base":"n","raw_reference":"fruit","source_root":"/synthetic","relative_path":"fruit.json","source_sha256":"a"*64,"ordinal":0,"stage_bindings":[{"source_index":0,"source_stage":"request_headers","stage":"headers","transaction":"pear-tx"}]}
        rrec={"root":"/synthetic","path":"fruit.json","source_file_sha256":"a"*64,"ordinal":0,
              "disposition":"all_phases_observed_incomplete","expected":{"status":452},
              "assertions":[{"field":"status","expected":452,"actual":453,"disposition":"mismatch"}],
              "actual":{"stages":[{"stage":"request_headers","status":453}]}}
        rman={"producer_schema":RUST_BATCH_SCHEMA,"suite":"synthetic-fruit","revision":"r1","base":"r","raw_reference":"fruit","root":"/synthetic","relative_path":"fruit.json","source_sha256":"a"*64,"ordinal":0,"stage_bindings":[{"source_index":0,"source_stage":"request_headers","stage":"headers","transaction":"pear-tx"}]}
        n=adapt_native_batch(nrec,nman); r=adapt_rust_batch(rrec,rman)
        self.assertEqual(n["actual"]["stages"][0]["status"],451)
        self.assertEqual(r["actual"]["stages"][0]["status"],453)
        self.assertEqual(n["assertion"],nrec["http_assertion"])
        self.assertEqual(n["expected_assertions"],nrec["expected_assertions"])
        self.assertEqual(n["assertions"],nrec["assertions"])
        self.assertEqual(r["assertion"],rrec["assertions"])
        self.assertEqual(r["original"]["expected"],{"status":452})
        # Mutating verdict data cannot rewrite raw measured stages.
        rrec["assertions"][0]["actual"] = 999
        self.assertEqual(r["actual"]["stages"][0]["status"],453)
        nrec["http_assertion"]["actual"] = 999
        self.assertEqual(n["actual"]["stages"][0]["status"],451)

    def test_producer_to_projection_changed_hash_wrong_ordinal_and_unavailable(self):
        from stage_projection import (adapt_rust_batch, adapt_native_batch,
                                      RUST_BATCH_SCHEMA, NATIVE_BATCH_SCHEMA)
        # Exercise actual adapter outputs, not hand-built projected records.
        nrec = {"source_root":"/fixtures", "relative_path":"x.json", "source_sha256":"e"*64,
                "ordinal":0, "execution":"child_result_valid", "child_exit_code":0,
                "observation":{"stages":[{"stage":"request_headers", "status":451,"intervention":True}],"phase_calls":phase_call_ledger()}}
        rrec = {"root":"/fixtures", "path":"x.json", "source_file_sha256":"e"*64,
                "ordinal":0, "disposition":"all_phases_observed_incomplete",
                "actual":{"stages":[{"stage":"request_headers", "status":451}]}}
        nman = {"producer_schema":NATIVE_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r1",
                "base":"n", "raw_reference":"n:0", "source_root":"/fixtures", "relative_path":"x.json",
                "source_sha256":"e"*64, "ordinal":0, "stage_bindings":[{"source_index":0,
                "source_stage":"request_headers", "stage":"headers", "transaction":"t"}]}
        rman = {"producer_schema":RUST_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r1",
                "base":"n", "raw_reference":"r:0", "root":"/fixtures", "relative_path":"x.json",
                "source_sha256":"e"*64, "ordinal":0, "stage_bindings":[{"source_index":0,
                "source_stage":"request_headers", "stage":"headers", "transaction":"t"}]}
        def project():
            n, r = adapt_native_batch(nrec, nman), adapt_rust_batch(rrec, rman)
            d = dict(zip(IDENTITY, ("synthetic-fruit", "r1", "/fixtures", "x.json", "e"*64,
                                    0, "n", "headers", "t")))
            d["bindings"] = {side:{"ordinal":0,"stage":"headers","transaction":"t"}
                              for side in ("native", "rust")}
            return project_pair(n, r, d, ["status"])
        self.assertEqual(project()["actual_fields"][0]["disposition"], "equal")
        rman["source_sha256"] = "f"*64
        # Rust adapter rejects a manifest that does not attest the actual producer row.
        with self.assertRaises(ValueError): project()
        rman["source_sha256"] = "e"*64
        rrec["ordinal"] = 1
        with self.assertRaises(ValueError): project()
        rrec["ordinal"] = 0
        rrec["disposition"] = "unavailable"
        out = project()
        self.assertEqual(out["mapping"]["reliability"], "unavailable_or_unreliable")
        self.assertEqual(out["actual_fields"][0]["disposition"], "not_comparable")

    def test_real_producer_valid_sibling_is_not_lost(self):
        from stage_projection import adapt_rust_batch, RUST_BATCH_SCHEMA
        record = {"root":"/fixtures", "path":"fruit.json", "source_file_sha256":"b"*64,
                  "ordinal":1, "disposition":"all_phases_observed_incomplete",
                  "actual":{"stages":[{"stage":"request_headers", "status":204}]}}
        manifest = {"producer_schema":RUST_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r2",
                    "base":"rust", "raw_reference":"fruit.json:1", "root":"/fixtures",
                    "relative_path":"fruit.json", "source_sha256":"b"*64, "ordinal":1,
                    "stage_bindings":[{"source_index":0, "source_stage":"request_headers",
                                        "stage":"headers", "transaction":"sibling"}]}
        adapted = adapt_rust_batch(record, manifest)
        self.assertEqual(adapted["ordinal"], 1)
        self.assertEqual(adapted["actual"]["stages"][0]["status"], 204)

    def test_wrong_binding_and_attestation_are_not_observations(self):
        from stage_projection import adapt_rust_batch, RUST_BATCH_SCHEMA
        record = {"root":"/fixtures", "path":"x.json", "source_file_sha256":"c"*64,
                  "ordinal":0, "disposition":"all_phases_observed_incomplete",
                  "actual":{"stages":[{"stage":"request_headers", "status":403}]}}
        manifest = {"producer_schema":RUST_BATCH_SCHEMA, "root":"/fixtures", "relative_path":"x.json",
                   "source_sha256":"c"*64, "ordinal":0, "stage_bindings":[{"source_index":0,
                   "source_stage":"request_body", "stage":"headers", "transaction":"t"}]}
        out = adapt_rust_batch(record, manifest)
        self.assertNotIn("status", out["observation"]["stages"][0])
        manifest["ordinal"] = False
        with self.assertRaises(ValueError): adapt_rust_batch(record, manifest)

    def test_native_binding_and_attestation_fail_closed(self):
        from stage_projection import adapt_native_batch
        n, _, _ = records()
        n.update({"source_root":"/synthetic", "relative_path":"pear.json", "source_sha256":"a"*64,
                  "ordinal":0,"observation":{"stages":[]}})
        m={"producer_schema":"modsec-reference-run-batch/v1", "source_root":"/synthetic",
           "relative_path":"pear.json", "source_sha256":"a"*64,"ordinal":False,"stage_bindings":[]}
        with self.assertRaises(ValueError): adapt_native_batch(n,m)

    def test_malformed_child_exit_code_is_unreliable_and_retained(self):
        from stage_projection import adapt_native_batch, NATIVE_BATCH_SCHEMA
        record = {"source_root":"/fixtures", "relative_path":"x.json", "source_sha256":"a"*64,
                  "ordinal":0, "status":"observed", "execution":"child_result_valid", "child_exit_code":False,
                  "observation":{"stages":[{"stage":"request_headers", "status":451,"intervention":True}],"phase_calls":phase_call_ledger()}}
        manifest = {"producer_schema":NATIVE_BATCH_SCHEMA, "suite":"synthetic-fruit", "revision":"r1",
                    "base":"native", "raw_reference":"source:0", "source_root":"/fixtures",
                    "relative_path":"x.json", "source_sha256":"a"*64, "ordinal":0,
                    "stage_bindings":[{"source_index":0,"source_stage":"request_headers","stage":"headers","transaction":"txn-1"}]}
        projected = adapt_native_batch(record, manifest)
        self.assertEqual(projected["reliability"], "unreliable")
        self.assertIs(projected["original"]["child_exit_code"], False)
        self.assertEqual(projected["observation"]["stages"][0]["status"], 451)
