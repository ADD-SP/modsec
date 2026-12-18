"""Synthetic fruit-format producer conversion tests; no fixture or runner access."""
import unittest
import json

from paired_report import paired_report
from producer_conversion import bind_load_observations, bind_rust_receipt_bundle, bind_measured_rust_receipts, convert_native, convert_native_retained_fixture, convert_rust, discover_source
from test_paired_report import inventory


SOURCE = {"path": "fruit.yaml", "sha256": "a" * 64, "ordinal": 0}


def bind_synthetic_load_receipts(rows, inv):
    """Add independently supplied synthetic receipts for consumer integration KATs.

    The text converters deliberately do not invent producer load provenance;
    these test-only records model the explicit receipt a caller must supply.
    """
    stages = inv["files"][0]["tests"][0]["stages"]
    profile = {"logical_profile": "fruit", "sha256": "fruit-profile"}
    observations = []
    for row in rows:
        producer = row["producer"]
        declaration = stages[row["stage_ordinal"]]["load_identity"][producer]
        observations.append({"path": row["path"], "sha256": row["sha256"], "ordinal": row["ordinal"],
            "stage_ordinal": row["stage_ordinal"], "producer": producer,
            "load_instance": declaration["load_instance"], "profile_identity": profile,
            "startup_observations": [["ENGINE_STATE", "On"]],
            **({"registration_observation": [["log_callback", "registered"]]} if producer == "native" else {})})
    return bind_load_observations(rows, observations)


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


def native_current(ids):
    lines = ["log_callback\tregistered", "load\t0"]
    for n, values in enumerate(ids, 1):
        tx = f"fruit{n}"
        lines += [f"TX\t{n}\tnative.m_id\t{tx}\t2f", f"ENGINE_STATE\t{n}\tinitial\tnative.getRuleEngineState\t1\tEnabled",
                  f"BIND\t{n}\tinitial\tnative.getRuleEngineState\t{tx}\t1\tEnabled"]
        for phase in ("CONNECTION", "URI", "REQUEST_HEADERS", "REQUEST_BODY", "RESPONSE_HEADERS", "RESPONSE_BODY", "LOGGING"):
            lines.append(f"PHASE\t{n}\tnative.m_id\t{tx}\t{phase}\t" + ("unavailable" if phase in ("REQUEST_BODY", "RESPONSE_BODY") else "0"))
        lines += [f"BOUND\t{n}\tHEADERS\tnative.m_id\t{tx}\t0\tintervention=0\tstatus=0",
                  f"request\t0\tintervention=0\tstatus=0",f"BOUND\t{n}\tLOGGING\tnative.m_id\t{tx}\t0",
                  f"logging\t{n}\t0\tstored_channel=observed"]
        for rid in values:
            lines += [f"RETAIN\t{n}\tLOGGING\tnative.RuleMessage.m_transaction.m_id\t{tx}\t{rid}\t1\t66",
                      f"rule\t{rid}\tphase=1"]
        lines.append(f"stage\t{n}\tresult=0")
    return "\n".join(lines)+"\n"


class ProducerConversionTests(unittest.TestCase):
    def test_measured_receipts_require_observed_ids_and_exact_load_bytes(self):
        transcript = ("MODE\tretained-v1\nLOAD\tok\t1\nTX\t0\trust.observer_transaction_id\t1\t2f\n"
            "STAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\taudit=false\t\n")
        rows = convert_rust(transcript, SOURCE)
        bundle = {"format": "modsec-rust-load-receipts-v1", "source_identity": SOURCE.copy(),
            "load_inputs": [{"ordinal": 0, "input_hex": "6162"}],
            "load_instances": [{"ordinal": 0, "result": "success", "instance_id": "load"}],
            "transactions": [{"stage_ordinal": 0, "load_instance_id": "load", "transaction_id": "1"}]}
        self.assertEqual(bind_measured_rust_receipts(rows, bundle, b"ab")[0]["rust_receipt"]["association"], "measured-observer-and-load-bytes")
        with self.assertRaisesRegex(ValueError, "load bytes"):
            bind_measured_rust_receipts(rows, bundle, b"ac")
        altered = {**bundle, "transactions": [{**bundle["transactions"][0], "transaction_id": "other"}]}
        with self.assertRaisesRegex(ValueError, "observed stage"):
            bind_measured_rust_receipts(rows, altered, b"ab")
        with self.assertRaisesRegex(ValueError, "observed stage"):
            bind_measured_rust_receipts(convert_rust(rust([[41]]), SOURCE), bundle, b"ab")

    def test_measured_receipt_binding_controls_swaps_duplicates_and_empty_bytes(self):
        transcript = ("MODE\tretained-v1\nLOAD\tok\t1\n"
            "TX\t0\trust.observer_transaction_id\t1\t2f\n"
            "STAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\taudit=false\t\n"
            "TX\t1\trust.observer_transaction_id\t2\t2f\n"
            "STAGE\t1\tHEADERS\tContinue\t\nSTAGE\t1\tLOGGING\tContinue\taudit=false\t\n")
        rows = convert_rust(transcript, SOURCE)
        base = {"format": "modsec-rust-load-receipts-v1", "source_identity": SOURCE.copy(),
            "load_inputs": [{"ordinal": 0, "input_hex": ""}],
            "load_instances": [{"ordinal": 0, "result": "success", "instance_id": "load"}],
            "transactions": [{"stage_ordinal": i, "load_instance_id": "load", "transaction_id": str(i + 1)} for i in range(2)]}
        bound = bind_measured_rust_receipts(rows, base, b"")
        self.assertEqual(len(bound), 2)
        for changed in ([{"stage_ordinal": 0, "load_instance_id": "load", "transaction_id": "2"},
                         {"stage_ordinal": 1, "load_instance_id": "load", "transaction_id": "1"}],
                        [{"stage_ordinal": 0, "load_instance_id": "load", "transaction_id": "1"},
                         {"stage_ordinal": 1, "load_instance_id": "load", "transaction_id": "1"}]):
            with self.assertRaisesRegex(ValueError, "observed stage"):
                bind_measured_rust_receipts(rows, {**base, "transactions": changed}, b"")
        with self.assertRaisesRegex(ValueError, "load bytes"):
            bind_measured_rust_receipts(rows, base, b"x")
        with self.assertRaisesRegex(ValueError, "load bytes"):
            bind_measured_rust_receipts(rows, {**base, "load_inputs": [{"ordinal": 0, "input_hex": "00"}]}, b"")
        self.assertEqual(bound[0]["rust_receipt"]["load_input_hex"], "")
        duplicate_observations = [dict(row, producer_transaction_id="1") for row in rows]
        duplicate_receipts = {**base, "transactions": [
            {"stage_ordinal": i, "load_instance_id": "load", "transaction_id": "1"}
            for i in range(2)]}
        with self.assertRaisesRegex(ValueError, "observed stage"):
            bind_measured_rust_receipts(duplicate_observations, duplicate_receipts, b"")
        self.assertNotIn("rust_receipt", bind_rust_receipt_bundle(convert_rust(rust([[41]]), SOURCE), {
            **base, "transactions": [{"stage_ordinal": 0, "load_instance_id": "load", "transaction_id": "1"}]}))

    def test_measured_receipt_positive_and_negative_downstream_report_kat(self):
        inv = inventory()
        inv["files"][0]["sha256"] = "a" * 64
        ident = inv["files"][0]["tests"][0]["identity"]
        ident["sha256"] = "a" * 64
        for stage in inv["files"][0]["tests"][0]["stages"]:
            stage["identity"]["sha256"] = "a" * 64
        transcript = ("MODE\tretained-v1\nLOAD\tok\t1\nTX\t0\trust.observer_transaction_id\t1\t2f\n"
            "STAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\taudit=false\t\n")
        rows = convert_rust(transcript, ident)
        bundle = {"format": "modsec-rust-load-receipts-v1", "source_identity": ident.copy(),
            "load_inputs": [{"ordinal": 0, "input_hex": "6162"}],
            "load_instances": [{"ordinal": 0, "result": "success", "instance_id": "load"}],
            "transactions": [{"stage_ordinal": 0, "load_instance_id": "load", "transaction_id": "1"}]}
        measured = bind_measured_rust_receipts(rows, bundle, b"ab")
        report = paired_report(inv, [], measured)
        rust = report["rows"][0]["rust"][0]
        self.assertEqual(rust["raw"]["rust_receipt"]["association"], "measured-observer-and-load-bytes")
        self.assertIsNone(rust["actual_ordered_ids"])
        swapped = {**bundle, "transactions": [{**bundle["transactions"][0], "transaction_id": "2"}]}
        with self.assertRaisesRegex(ValueError, "observed stage"):
            bad = bind_measured_rust_receipts(rows, swapped, b"ab")
            paired_report(inv, [], bad)

    def test_supplied_versioned_rust_receipts_bind_exact_load_and_transactions(self):
        rows = convert_rust(rust([[41], []]), SOURCE)
        bundle = {"format": "modsec-rust-load-receipts-v1",
            "source_identity": SOURCE.copy(),
            "load_inputs": [{"ordinal": 0, "input_hex": "53656352756c65456e67696e65204f6e"}],
            "load_instances": [{"ordinal": 0, "result": "success", "instance_id": "fruit-load-a"}],
            "transactions": [{"stage_ordinal": 0, "load_instance_id": "fruit-load-a", "transaction_id": "fruit-tx-a"},
                             {"stage_ordinal": 1, "load_instance_id": "fruit-load-a", "transaction_id": "fruit-tx-b"}]}
        bound = bind_rust_receipt_bundle(rows, bundle)
        self.assertEqual(bound[0]["rust_receipt"]["load_input_hex"], bundle["load_inputs"][0]["input_hex"])
        self.assertEqual([r["rust_receipt"]["transaction_id"] for r in bound], ["fruit-tx-a", "fruit-tx-b"])
        self.assertNotIn("rust_receipt", rows[0])

    def test_rust_startup_receipt_is_measured_and_fail_closed(self):
        from producer_conversion import bind_rust_receipt_bundle
        rows = convert_rust(rust([[41], []]), SOURCE)
        payload = "53656352756c65456e67696e65204f6e"
        bundle = {"format": "modsec-rust-load-receipts-v1", "source_identity": SOURCE.copy(),
            "load_inputs": [{"ordinal": 0, "input_hex": payload}],
            "load_instances": [{"ordinal": 0, "result": "success", "instance_id": "load",
                "profile_identity": {"kind": "inline_rules", "input_hex": payload},
                "startup_observations": ["rule_engine_mode_setting=Explicit(On)", "rule_engine_mode=On"]}],
            "transactions": [{"stage_ordinal": 0, "load_instance_id": "load", "transaction_id": "a"},
                             {"stage_ordinal": 1, "load_instance_id": "load", "transaction_id": "b"}]}
        bound = bind_rust_receipt_bundle(rows, bundle)
        self.assertEqual(bound[0]["transaction_association"], {
            "load_instance": "load", "profile_identity": bundle["load_instances"][0]["profile_identity"],
            "startup_observations": bundle["load_instances"][0]["startup_observations"]})
        for load in (
            {**bundle["load_instances"][0], "profile_identity": {"kind": "inline_rules", "input_hex": "00"}},
            {**bundle["load_instances"][0], "startup_observations": ["fabricated", "rule_engine_mode=On"]},
        ):
            invalid = {**bundle, "load_instances": [load]}
            with self.assertRaisesRegex(ValueError, "measured profile identity"):
                bind_rust_receipt_bundle(rows, invalid)

    def test_supplied_receipts_survive_converter_to_report_without_inventing_linkage(self):
        rows = [dict(path=SOURCE["path"], sha256=SOURCE["sha256"], ordinal=0,
                     stage_ordinal=0, producer="rust", logging_completed=True,
                     native_stage_boundary=True, stored_channel_observed=True,
                     actual_ordered_ids=[], status="complete")]
        bundle = {"format": "modsec-rust-load-receipts-v1",
            "source_identity": SOURCE.copy(),
            "load_inputs": [{"ordinal": 0, "input_hex": ""}],
            "load_instances": [{"ordinal": 0, "result": "success", "instance_id": "fruit-load"}],
            "transactions": [{"stage_ordinal": 0, "load_instance_id": "fruit-load",
                              "transaction_id": "fruit-tx"}]}
        bound = bind_rust_receipt_bundle(rows, bundle)
        inv = {"files": [{"path": SOURCE["path"], "sha256": SOURCE["sha256"],
            "tests": [{"identity": SOURCE, "stages": [{"ordinal": 0,
                "identity": {**SOURCE, "stage_ordinal": 0},
                "expectation": {"log": {"no_expect_id": 41}},
                "load_identity": {"rust": {"load_instance": "rust:declared",
                    "profile_identity": {"logical_profile": "fruit", "sha256": "profile"}}}}]}]}]}
        report = paired_report(inv, [], bound)
        rust = report["rows"][0]["rust"][0]
        self.assertEqual(rust["raw"]["rust_receipt"]["load_input_hex"], "")
        self.assertEqual(rust["raw"]["rust_receipt"]["transaction_id"], "fruit-tx")
        self.assertEqual(rust["observation_status"], "load_evidence_unavailable")
        self.assertEqual(report["rows"][0]["observed_behavior_agreement"], "unavailable")

    def test_supplied_receipts_reject_missing_changed_and_detached_associations(self):
        rows = convert_rust(rust([[41]]), SOURCE)
        good = {"format": "modsec-rust-load-receipts-v1", "source_identity": SOURCE.copy(), "load_inputs": [{"ordinal": 0, "input_hex": "61"}],
            "load_instances": [{"ordinal": 0, "result": "success", "instance_id": "load-a"}],
            "transactions": [{"stage_ordinal": 0, "load_instance_id": "load-a", "transaction_id": "tx-a"}]}
        variants = [dict(good, format="v2"), {k: v for k, v in good.items() if k != "source_identity"}, dict(good, transactions=[]),
            dict(good, load_inputs=[{"ordinal": 0, "input_hex": "a"}]),
            {**good, "transactions": [{**good["transactions"][0], "load_instance_id": "sibling"}]},
            {**good, "load_instances": [{**good["load_instances"][0], "result": "failure"}]},
            {**good, "transactions": [{**good["transactions"][0], "transaction_id": ""}]}]
        for bundle in variants:
            with self.subTest(bundle=bundle), self.assertRaises(ValueError):
                bind_rust_receipt_bundle(rows, bundle)

        sibling = {**good, "source_identity": {**SOURCE, "path": "sibling.yaml"}}
        with self.assertRaisesRegex(ValueError, "source identity"):
            bind_rust_receipt_bundle(rows, sibling)
        non_rust = [{**rows[0], "producer": "native"}]
        with self.assertRaisesRegex(ValueError, "source identity"):
            bind_rust_receipt_bundle(non_rust, good)

    def test_receipt_bundle_rejects_boolean_positions_and_sibling_transactions(self):
        rows = convert_rust(rust([[41]]), SOURCE)
        bundle = {"format": "modsec-rust-load-receipts-v1",
            "source_identity": SOURCE.copy(),
            "load_inputs": [{"ordinal": 0, "input_hex": ""}],
            "load_instances": [{"ordinal": 0, "result": "success", "instance_id": "fruit-load"}],
            "transactions": [{"stage_ordinal": 0, "load_instance_id": "fruit-load",
                              "transaction_id": "fruit-tx"}]}
        bad_positions = dict(bundle, load_inputs=[{"ordinal": False, "input_hex": ""}])
        bad_links = dict(bundle, transactions=[{**bundle["transactions"][0],
                                                "load_instance_id": "sibling-load"}])
        for bad in (bad_positions, bad_links):
            with self.subTest(bundle=bad), self.assertRaises(ValueError):
                bind_rust_receipt_bundle(rows, bad)

    def test_versioned_rust_observations_preserve_bytes_order_and_transaction_identity(self):
        transcript = ("MODE\tretained-v1\nLOAD\tok\t1\nTX\t0\trust.observer_transaction_id\tfruit-a\t2f\n"
          "STAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\taudit=false\t41,41\n"
          "RETAINV1\t0\t0\tfruit-a\t41\t1\t6170706c65\t-\t746167,746167\n"
          "RETAINV1\t0\t1\tfruit-a\t41\t1\t\t\t\n"
          "TX\t1\trust.observer_transaction_id\tfruit-b\t2f\n"
          "STAGE\t1\tHEADERS\tContinue\t\nSTAGE\t1\tLOGGING\tContinue\taudit=false\t\n")
        rows = convert_rust(transcript, SOURCE)
        self.assertEqual(rows[0]["retained_v1_observations"][0]["message_hex"], "6170706c65")
        self.assertEqual(rows[0]["retained_v1_observations"][0]["tags_hex"], ["746167", "746167"])
        self.assertEqual(rows[0]["retained_v1_observations"][1]["message_hex"], "")
        self.assertEqual(rows[0]["retained_v1_observations"][1]["logdata_hex"], "")
        self.assertEqual(rows[1]["retained_v1_observations"], [])
        self.assertTrue(rows[1]["retained_v1_observations_available"])

    def test_versioned_rust_observations_reject_identity_conflicts_and_bad_shapes(self):
        base = ("MODE\tretained-v1\nLOAD\tok\t1\nTX\t0\trust.observer_transaction_id\tfruit-a\t2f\n"
          "STAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\taudit=false\t41\n")
        for record in ("RETAINV1\t0\t0\twrong\t41\t1\t61\t-\t-\n",
                       "RETAINV1\t0\t1\tfruit-a\t41\t1\t61\t-\t-\n",
                       "RETAINV1\t0\t0\tfruit-a\t42\t1\t61\t-\t-\n",
                       "RETAINV1\t0\t0\tfruit-a\t41\t1\tz1\t-\t-\n"):
            with self.subTest(record=record), self.assertRaises(ValueError):
                convert_rust(base + record, SOURCE)

    def test_retained_v1_requires_prior_identity_for_every_stage_including_no_match(self):
        no_match = ("MODE\tretained-v1\nLOAD\tok\t1\n"
                    "STAGE\t0\tHEADERS\tContinue\t\n"
                    "STAGE\t0\tLOGGING\tContinue\taudit=false\t\n")
        with self.assertRaisesRegex(ValueError, "identity"):
            convert_rust(no_match, SOURCE)

        # An identity receipt after stage execution cannot retroactively bind it.
        late_identity = no_match + "TX\t0\trust.observer_transaction_id\tfruit-a\t2f\n"
        with self.assertRaisesRegex(ValueError, "identity"):
            convert_rust(late_identity, SOURCE)

        # Nor may an otherwise valid empty-stage receipt be attached to a phantom stage.
        phantom = "MODE\tretained-v1\nLOAD\tok\t1\nTX\t0\trust.observer_transaction_id\tfruit-a\t2f\n" + \
            "STAGE\t0\tHEADERS\tContinue\t\nSTAGE\t0\tLOGGING\tContinue\taudit=false\t\n" + \
            "TX\t1\trust.observer_transaction_id\tfruit-b\t2f\n"
        with self.assertRaisesRegex(ValueError, "identities"):
            convert_rust(phantom, SOURCE)

    def test_actual_stage_producer_transcript_flows_through_report(self):
        """Run the actual executable; decode its retained channel and report it."""
        import subprocess
        from pathlib import Path

        root = Path(__file__).resolve().parents[2]
        rules = ('SecRuleEngine On\nSecRule REQUEST_URI "@contains /fruit" '
                 '"id:73021,phase:1,pass,msg:\'apple-label\',tag:\'fruit\',tag:\'fruit\'"\n'
                 'SecRule REQUEST_URI "@contains /fruit" "id:73022,phase:1,pass,msg:\'pear-label\'"\n')
        stream = (f"RULES\t{rules.encode().hex()}\n"
                  "STAGE\t0\t474554\t2f6672756974\t\n"
                  "STAGE\t1\t474554\t2f766567657461626c65\t\n")
        binary = root / "target/debug/modsec-unit-replay"
        if not binary.exists():
            subprocess.run(["cargo", "build", "--locked", "-p", "modsec-unit-replay"],
                           cwd=root, check=True)
        transcript = subprocess.run([str(binary), "--stage", "--retain-v1"], input=stream,
                                    text=True, capture_output=True, check=True).stdout
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        converted = convert_rust(transcript, SOURCE)
        raw_observation = converted[0]["retained_v1_observations"][0]
        self.assertEqual(raw_observation["message_hex"], "6170706c652d6c6162656c")
        self.assertEqual(raw_observation["tags_hex"], ["6672756974", "6672756974"])
        self.assertEqual(converted[0]["retained_v1_observations"][1]["tags_hex"], [])
        labels = [{"stage_ordinal": 0, "position": raw_observation["position"],
                   "phase": "LOGGING", "rule_id": raw_observation["rule_id"],
                   "label": bytes.fromhex(raw_observation["message_hex"]).decode("utf-8")},
                  {"stage_ordinal": 0, "position": 1, "phase": "LOGGING", "rule_id": 73022,
                   "label": "pear-label"}]
        converted = convert_rust(transcript, SOURCE, labels)
        decoded = bind_synthetic_load_receipts(converted, inv)
        report = paired_report(inv, [], decoded)
        rows = [row["rust"][0] for row in report["rows"]]
        self.assertEqual(rows[0]["actual_ordered_ids"], [73021, 73022])
        self.assertEqual(rows[0]["retained_message_observations"][0]["label"], "apple-label")
        self.assertEqual(rows[1]["actual_ordered_ids"], [])
        self.assertEqual(rows[1]["retained_message_observations"], [])
        self.assertTrue(all(item["retained_message_observations_available"] is True
                            for item in rows))

    def test_two_measured_fruit_producers_join_without_invented_load_receipts(self):
        """Run both real producers on the checked-in inert byte-identical fixture."""
        import hashlib
        import json
        import shlex
        import subprocess
        import tempfile
        from pathlib import Path
        from paired_report import paired_report

        root = Path(__file__).resolve().parents[2]
        evidence = Path(__file__).with_name("fixtures") / "retained-fruit"
        rules_path = evidence / "fruit.conf"
        rust_input = (evidence / "rust-input.txt").read_bytes()
        rules = rules_path.read_bytes()
        self.assertEqual(hashlib.sha256(rules).hexdigest(),
                         "d39bc2389435ee5067e863266cdd395b2662c5cad4759dd27ac7619fa84373c8")
        self.assertEqual(rust_input.splitlines()[0].split(b"\t", 1)[1], rules.hex().encode())
        native_source = evidence / "client.cpp"
        flags = shlex.split(subprocess.check_output(
            ["pkg-config", "--cflags", "--libs", "modsecurity"], text=True))
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            native = tmp_path / "native"
            subprocess.run(["c++", "-std=c++17", "-Wall", "-Wextra", "-pedantic",
                            str(native_source), *flags, "-o", str(native)], check=True)
            native_run = subprocess.run([str(native)], cwd=evidence, capture_output=True, check=True)
            rust_bin = root / "target/debug/modsec-unit-replay"
            if not rust_bin.exists():
                subprocess.run(["cargo", "build", "--locked", "-p", "modsec-unit-replay"],
                               cwd=root, check=True)
            rust_run = subprocess.run([str(rust_bin), "--stage", "--retain-v1", "--load-receipts-v1"],
                                      input=rust_input, capture_output=True, check=True)

        native_text = native_run.stdout.decode("utf-8")
        source = {"path": "fruit.conf", "sha256": hashlib.sha256(rules).hexdigest(), "ordinal": 0}
        # Exercise the existing public conversion route, not a fixture-only
        # alternate path; it validates the native producer's own record shape.
        native_rows = convert_native(native_text, source)
        self.assertTrue(all(row["logging_completed"] and row["native_stage_boundary"] and
                            row["stored_channel_observed"] for row in native_rows))
        self.assertEqual(native_rows[0]["observed_return_codes"],
                         {"URI": 1, "HEADERS": 1, "LOGGING": 1})
        native_stages = [row["stored_messages"] for row in native_rows]
        self.assertEqual([[m["rule_id"] for m in stage] for stage in native_stages],
                         [[73021, 73022], []])
        self.assertEqual(native_stages[0][0]["tags_hex"], ["6672756974", "6672756974"])
        self.assertEqual(native_stages[0][1]["message_hex"], "")
        self.assertEqual(native_stages[1], [])
        native_associations = [(row["producer_load_instance"], row["producer_transaction_id"])
                               for row in native_rows]
        fixture_bytes = (Path(__file__).with_name("fixtures") / "retained-fruit" / "fruit.conf").read_bytes()
        self.assertEqual([bytes.fromhex(row["producer_load_input_hex"]) for row in native_rows],
                         [fixture_bytes, fixture_bytes])
        self.assertEqual([row["producer_load_return"] for row in native_rows], ["2", "2"])
        self.assertEqual([load for load, _ in native_associations], ["0", "0"])
        self.assertTrue(all(txid for _, txid in native_associations))
        self.assertNotEqual(native_associations[0][1], native_associations[1][1])

        rust_text = rust_run.stdout.decode("utf-8")
        rust_records = convert_rust(rust_text, source)
        receipt_line = next(line for line in rust_run.stderr.decode().splitlines()
                            if line.startswith("RUST_RECEIPTS_V1\t"))
        receipts = json.loads(receipt_line.split("\t", 1)[1])
        self.assertEqual(receipts["load_inputs"], [{"ordinal": 0, "input_hex": rules.hex()}])
        self.assertEqual([tx["stage_ordinal"] for tx in receipts["transactions"]], [0, 1])
        self.assertEqual([tx["load_instance_id"] for tx in receipts["transactions"]], ["0", "0"])
        receipts["source_identity"] = source
        rust_records = bind_rust_receipt_bundle(rust_records, receipts)
        retained = rust_records[0]["retained_v1_observations"]
        self.assertEqual([m["rule_id"] for m in retained], [73021, 73022])
        self.assertEqual(retained[0]["tags_hex"], ["6672756974", "6672756974"])
        self.assertIsNone(retained[1]["message_hex"])
        self.assertIsNone(retained[1]["logdata_hex"])
        self.assertEqual(retained[1]["tags_hex"], [])
        self.assertEqual(rust_records[1]["actual_ordered_ids"], [])
        self.assertEqual([(row["producer_load_instance"], row["producer_transaction_id"])
                          for row in rust_records], [(0, "1"), (0, "2")])
        self.assertEqual([row["rust_receipt"]["load_input_hex"] for row in rust_records],
                         [rules.hex(), rules.hex()])
        changed_input = rust_input.replace(rules.hex().encode(), (rules + b"# changed\n").hex().encode(), 1)
        changed = subprocess.run([str(rust_bin), "--stage", "--retain-v1", "--load-receipts-v1"],
                                 input=changed_input, capture_output=True)
        self.assertEqual(changed.returncode, 0, changed.stderr.decode())
        changed_receipt = json.loads(next(line for line in changed.stderr.decode().splitlines()
                                          if line.startswith("RUST_RECEIPTS_V1\t")).split("\t", 1)[1])
        self.assertEqual(bytes.fromhex(changed_receipt["load_inputs"][0]["input_hex"]), rules + b"# changed\n")

        # The actual Rust producer receipts preserve consumed source bytes and
        # transaction association; they still do not establish inventory/profile provenance.
        inventory = {"files": [{"path": source["path"], "sha256": source["sha256"], "tests": [{
            "identity": source, "stages": [
                {"ordinal": i, "identity": {**source, "stage_ordinal": i},
                 "expectation": {"log": {"expect_ids": [73021, 73022]}} if i == 0 else
                                {"log": {"no_expect_id": 73021}}}
                for i in range(2)]}]}]}
        native_rows = [{**row, "raw_output": native_text} for row in native_rows]
        rust_rows = [{**record, "startup_observations": None} for record in rust_records]
        report = paired_report(inventory, native_rows, rust_rows)
        self.assertEqual([r["actual_ids_comparison"] for r in report["rows"]],
                         ["unavailable", "unavailable"])
        reported_native = [row["native"][0] for row in report["rows"]]
        self.assertEqual([bytes.fromhex(row["producer_load_input_hex"]) for row in reported_native],
                         [fixture_bytes, fixture_bytes])
        self.assertEqual([row["producer_load_return"] for row in reported_native], ["2", "2"])
        self.assertEqual([row["producer_load_instance"] for row in reported_native], ["0", "0"])
        self.assertEqual([row["producer_transaction_id"] for row in reported_native],
                         [row["producer_transaction_id"] for row in native_rows])
        self.assertEqual(report["rows"][0]["native"][0]["raw"]["actual_ordered_ids"], [73021, 73022])
        self.assertIsNone(report["rows"][0]["native"][0]["actual_ordered_ids"])
        # Changed and missing native-side inputs remain unavailable; they must
        # not be converted into compatibility/equality judgments.
        changed = [dict(row) for row in native_rows]
        changed[0] = {**changed[0], "actual_ordered_ids": [73022, 73021]}
        changed_report = paired_report(inventory, changed, rust_rows)
        self.assertEqual(changed_report["rows"][0]["actual_ids_comparison"], "unavailable")
        missing_report = paired_report(inventory, [], rust_rows)
        self.assertEqual(missing_report["rows"][0]["native"], [])
        self.assertEqual(missing_report["rows"][0]["actual_ids_comparison"], "unavailable")

    def test_supplied_rust_retained_labels_flow_through_binding_and_reporting(self):
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        ids = [[41, 41], []]
        observations = [
            {"stage_ordinal": 0, "position": 0, "phase": "LOGGING", "rule_id": 41, "label": "apple"},
            {"stage_ordinal": 0, "position": 1, "phase": "LOGGING", "rule_id": 41, "label": "pear"},
        ]
        converted = convert_rust(rust(ids), SOURCE, observations)
        self.assertEqual(converted[0]["retained_message_observations"][1]["label"], "pear")
        self.assertEqual(converted[1]["retained_message_observations"], [])
        self.assertNotIn("retained_message_observations_available", convert_rust(rust(ids), SOURCE)[0])
        bound = bind_synthetic_load_receipts(converted, inv)
        report = paired_report(inv, [], bound)
        observed = report["rows"][0]["rust"][0]
        self.assertEqual(observed["retained_message_observations"][0]["label"], "apple")
        self.assertEqual(observed["actual_ordered_ids"], [41, 41])
        self.assertEqual(report["rows"][0]["actual_ids_comparison"], "unavailable")
        self.assertEqual(observed["retained_message_observations_available"], True)
        for bad in (observations[:1], [dict(observations[0], rule_id=42), observations[1]],
                    [observations[0], dict(observations[1], position=0)],
                    [observations[0], dict(observations[1], label="")],
                    [dict(observations[0], phase="BODY"), observations[1]]):
            with self.assertRaises(ValueError):
                convert_rust(rust(ids), SOURCE, bad)

    def test_native_fixture_adapter_rejects_malformed_and_missing_shape(self):
        from pathlib import Path
        raw = (Path(__file__).with_name("fixtures") / "retained-fruit" / "native.stdout").read_text()
        wrong_count = raw.replace("SNAPSHOT\t0\tLOGGING\t3137393734343737343631392e393234363239\t2",
                                  "SNAPSHOT\t0\tLOGGING\t3137393734343737343631392e393234363239\t3")
        for broken in (raw.replace("\t2\t6672756974\t6672756974", "\t3\t6672756974\t6672756974", 1),
                       raw.replace("SNAPSHOT\t0\tLOGGING\t", "SNAPSHOT\t0\tNOLOG\t", 1),
                       raw.replace("MESSAGE\t0\tLOGGING\t0", "MESSAGE\t0\tLOGGING\t1", 1),
                       wrong_count,
                       raw.replace("RETURN\t1\tLOGGING\t1", "RETURN\t1\tLOGGING\t-1")):
            with self.subTest(broken=broken[-80:]), self.assertRaises(ValueError):
                convert_native(broken, SOURCE)

    def test_native_fixture_load_transaction_associations_fail_closed(self):
        from pathlib import Path
        raw = (Path(__file__).with_name("fixtures") / "retained-fruit" / "native.stdout").read_text()
        tx_lines = [line for line in raw.splitlines() if line.startswith("TX\t")]
        self.assertEqual(len(tx_lines), 2)
        # The producer-local load ordinal must resolve to the observed load;
        # every transaction needs a unique, nonempty actual transaction ID.
        for bad in (
            raw.replace(tx_lines[0], tx_lines[0].replace("TX\t0\t0\t", "TX\t0\t1\t", 1)),
            raw.replace(tx_lines[0], tx_lines[0].replace("TX\t0\t0\t", "TX\t0\t\t", 1)),
            raw.replace(tx_lines[1], tx_lines[1].replace(tx_lines[1].split("\t")[3],
                                                        tx_lines[0].split("\t")[3], 1)),
            raw.replace("LOAD_INSTANCE\t0\treturn=2\n", ""),
        ):
            with self.subTest(bad=bad[:80]), self.assertRaises(ValueError):
                convert_native(bad, SOURCE)
    def test_legacy_rust_report_schema_is_unchanged_without_opt_in_channel(self):
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        rows = bind_synthetic_load_receipts(convert_rust(rust([[41], []]), SOURCE), inv)
        report = paired_report(inv, [], rows)
        observed = report["rows"][0]["rust"][0]
        self.assertEqual(set(observed), {"source_record_index", "raw", "observation_status",
            "load_binding_status", "actual_ordered_ids", "callback_observation", "host_status", "assertions"})
        self.assertNotIn("retained_message_observations_available", observed)
        self.assertNotIn("retained_message_observations", observed)

    def test_external_load_binding_is_positioned_fail_closed_and_keeps_legacy_unknown(self):
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        rows = convert_rust(rust([[41], [42]]), discover_source(inv, "fruit.yaml", 0))
        self.assertNotIn("startup_observations", rows[0])
        bound = bind_synthetic_load_receipts(rows, inv)
        self.assertEqual([r["stage_ordinal"] for r in bound], [0, 1])
        self.assertEqual([r["actual_ordered_ids"] for r in bound], [[41], [42]])
        observations = []
        for row in rows:
            observations.append({"path": row["path"], "sha256": row["sha256"], "ordinal": row["ordinal"],
                "stage_ordinal": row["stage_ordinal"], "producer": "rust", "load_instance": "same-label",
                "profile_identity": {"logical_profile": "fruit", "sha256": "fruit-profile"},
                "startup_observations": [["ENGINE_STATE", "On"]]})
        with self.assertRaises(ValueError): bind_load_observations(rows, observations[:1])
        with self.assertRaises(ValueError): bind_load_observations(rows, observations + [observations[0]])
        shifted = [dict(x, stage_ordinal=x["stage_ordinal"] + 1) for x in observations]
        with self.assertRaises(ValueError): bind_load_observations(rows, shifted)

    def test_separate_declared_load_input_is_bound_by_full_stage_position(self):
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        declarations = {"entries": []}
        for stage in range(2):
            declarations["entries"].append({
                "path": "fruit.yaml", "sha256": SOURCE["sha256"], "ordinal": 0,
                "stage_ordinal": stage,
                "producers": {p: {"load_instance": f"{p}:fruit:load-0",
                    "profile_identity": {"logical_profile": "fruit", "sha256": "fruit-profile"}}
                    for p in ("native", "rust")}})
        n = bind_synthetic_load_receipts(convert_native(native([[41], [42]]), SOURCE), inv)
        r = bind_synthetic_load_receipts(convert_rust(rust([[41], [42]]), SOURCE), inv)
        for stage in inv["files"][0]["tests"][0]["stages"]:
            stage.pop("load_identity", None)
        report = paired_report(inv, n, r, load_declarations=declarations)
        self.assertEqual([x["actual_ids_comparison"] for x in report["rows"]], ["equal", "equal"])
        shifted = {"entries": declarations["entries"][:1]}
        rejected = paired_report(inv, n, r, load_declarations=shifted)
        self.assertEqual([x["actual_ids_comparison"] for x in rejected["rows"]],
                         ["equal", "unavailable"])
        duplicate = {"entries": declarations["entries"] + [declarations["entries"][0]]}
        rejected = paired_report(inv, n, r, load_declarations=duplicate)
        self.assertEqual(rejected["rows"][0]["native"][0]["observation_status"], "load_declaration_ambiguous")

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
        self.assertEqual([r["audit_decision"] for r in rust_rows], ["false", "false"])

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
        # go-ftw 2.3.0 treats expect_ids as one ContainsAllIds predicate,
        # not one assertion per requested ID.
        self.assertEqual([p["disposition"] for p in report["rows"][0]["native"][0]["assertions"]], ["failed"])

    def test_current_native_conversion_then_pair_report_preserves_stage_labels_and_receipt_mismatch(self):
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["stages"][0]["load_identity"]["native"] = {
            "load_instance": "native:fruit:load-0",
            "profile_identity": {"logical_profile": "fruit", "sha256": "fruit-profile"}}
        rows = convert_native(native_current([[41, 41], [42, 42]]), SOURCE)
        # Bind only the caller-provided effective-load receipt; measured startup
        # observations remain those emitted by conversion and must agree.
        for row in rows:
            row["transaction_association"] = {
                "load_instance": "native:fruit:load-0",
                "profile_identity": {"logical_profile": "fruit", "sha256": "fruit-profile"},
                "startup_observations": row["startup_observations"]}
        report = paired_report(inv, rows, [])
        self.assertEqual([row["actual_ordered_ids"] for row in rows], [[41, 41], [42, 42]])
        self.assertEqual(report["rows"][0]["native"][0]["assertions"][0]["disposition"], "passed")
        # A receipt altered after observation cannot produce a complete pair or
        # a passing assertion, even though both stages have the same label shape.
        rows[1]["transaction_association"]["startup_observations"] = [["ENGINE_STATE", "Disabled"]]
        negative = paired_report(inv, rows, [])
        self.assertEqual(negative["rows"][1]["native"][0]["observation_status"], "load_identity_mismatch")
        self.assertEqual(negative["rows"][1]["native"][0]["assertions"], [])
        self.assertEqual(negative["rows"][1]["actual_ids_comparison"], "unavailable")

    def test_late_startup_transcript_cannot_reach_paired_report_as_complete(self):
        inv = inventory()
        inv["files"][0]["sha256"] = SOURCE["sha256"]
        inv["files"][0]["tests"][0]["identity"]["sha256"] = SOURCE["sha256"]
        good = native_current([[41, 41], [42]])
        startup = ("TX\t1\tnative.m_id\tfruit1\t2f\n"
                   "ENGINE_STATE\t1\tinitial\tnative.getRuleEngineState\t1\tEnabled\n"
                   "BIND\t1\tinitial\tnative.getRuleEngineState\tfruit1\t1\tEnabled\n")
        malformed = good.replace(startup, "") + startup
        # The converter rejects the contradictory event chronology. Treating
        # rejection as absent native evidence leaves both comparisons unavailable.
        with self.assertRaises(ValueError):
            convert_native(malformed, SOURCE)
        rust_rows = bind_synthetic_load_receipts(convert_rust(rust([[41, 41], [42]]), SOURCE), inv)
        report = paired_report(inv, [], rust_rows)
        self.assertEqual(report["run_status"], "incomplete")
        self.assertEqual([row["actual_ids_comparison"] for row in report["rows"]],
                         ["unavailable", "unavailable"])
        self.assertTrue(all(not row["native"] for row in report["rows"]))

    def test_native_current_emissions_and_association_rejections(self):
        rows=convert_native(native_current([[41], []]), SOURCE)
        self.assertEqual([r["actual_ordered_ids"] for r in rows], [[41], []])
        self.assertEqual(rows[0]["startup_observations"],
                         [["ENGINE_STATE", "Enabled"], ["BOUND_ENGINE_STATE", "Enabled"]])
        callback = native_current([[41]]).replace("load\t0\n", "load\t0\nlog\t41\tphase=1\ttx=fruit1\tbytes=6672756974\n")
        row = convert_native(callback, SOURCE)[0]
        self.assertEqual(row["callback_logs"], [{"rule_id":41,"phase":1,"transaction_id":"fruit1","message_hex":"6672756974"}])
        self.assertEqual(row["phase_results"]["LOGGING"], 0)
        good=native_current([[41]])
        for bad in (good.replace("PHASE\t1\tnative.m_id\tfruit1\tCONNECTION\t0", "PHASE\t1\tnative.m_id\tfruit1\tCONNECTION\tunavailable"),
                    good.replace("BOUND\t1\tHEADERS\tnative.m_id\tfruit1\t0", "BOUND\t1\tHEADERS\tnative.m_id\tfruit1\t9"),
                    good.replace("BOUND\t1\tLOGGING\tnative.m_id\tfruit1\t0", "BOUND\t1\tLOGGING\tnative.m_id\tfruit1\t9"),
                    good.replace("BIND\t1\tinitial", "BIND\t1\tinitial")+good[good.index("BIND\t1\tinitial"):good.index("BIND\t1\tinitial")+good[good.index("BIND\t1\tinitial"):].index("\n")+1],
                    good.replace("native.getRuleEngineState\t1\tEnabled", "native.getRuleEngineState\t0\tDisabled"),
                    good.replace("request\t0\tintervention", "request\t3\tintervention"),
                    good.replace("native.m_id\tfruit1\tREQUEST_HEADERS", "native.m_id\twrong\tREQUEST_HEADERS"),
                    good.replace("PHASE\t1\tnative.m_id\tfruit1\tURI\t0\n", ""),
                    good.replace("stage\t1\tresult=0\n", "stage\t1\tresult=0\n") + "stage\t1\tresult=0\n",
                    good.replace("RETAIN\t1\tLOGGING\tnative.RuleMessage.m_transaction.m_id\tfruit1\t41", "RETAIN\t1\tLOGGING\tnative.RuleMessage.m_transaction.m_id\twrong\t41"),
                    good + good[good.index("BOUND\t1\tHEADERS"):good.index("BOUND\t1\tHEADERS")+good[good.index("BOUND\t1\tHEADERS"):].index("\n")+1],
                    good + good[good.index("request\t0"):good.index("request\t0")+good[good.index("request\t0"):].index("\n")+1]):
            with self.assertRaises(ValueError): convert_native(bad, SOURCE)

        # Phase records must remain attached to the invocation chronology, not
        # merely form a complete set that can be reordered after conversion.
        phase_uri = "PHASE\t1\tnative.m_id\tfruit1\tURI\t0\n"
        phase_conn = "PHASE\t1\tnative.m_id\tfruit1\tCONNECTION\t0\n"
        with self.assertRaises(ValueError):
            convert_native(good.replace(phase_conn + phase_uri, phase_uri + phase_conn), SOURCE)
        retain = "RETAIN\t1\tLOGGING\tnative.RuleMessage.m_transaction.m_id\tfruit1\t41\t1\t66\n"
        with self.assertRaises(ValueError):
            convert_native(good.replace(retain, "") + retain, SOURCE)
        startup = "TX\t1\tnative.m_id\tfruit1\t2f\nENGINE_STATE\t1\tinitial\tnative.getRuleEngineState\t1\tEnabled\nBIND\t1\tinitial\tnative.getRuleEngineState\tfruit1\t1\tEnabled\n"
        moved_startup = good.replace(startup, "") + startup
        duplicated_startup = good.replace(startup, "") + startup + startup
        header = "BOUND\t1\tHEADERS\tnative.m_id\tfruit1\t0\tintervention=0\tstatus=0\n"
        early_header = good.replace(header, "").replace("TX\t1\tnative.m_id", header + "TX\t1\tnative.m_id")
        for malformed in (moved_startup, duplicated_startup, early_header):
            with self.assertRaises(ValueError):
                convert_native(malformed, SOURCE)

    def test_retained_message_bytes_are_preserved_as_distinct_channel(self):
        raw = native_current([[41, 41], [41]])
        raw = raw.replace("\t41\t1\t66\n", "\t41\t1\t00ff\n", 1)
        rows = convert_native(raw, SOURCE)
        self.assertEqual(rows[0]["actual_ordered_ids"], [41, 41])
        self.assertEqual(rows[0]["stored_messages"][0], {
            "rule_id": 41, "transaction_id": "fruit1", "phase": 1, "message_hex": "00ff"})
        self.assertEqual(rows[0]["stored_messages"][1]["message_hex"], "66")
        self.assertEqual(rows[1]["stored_messages"][0]["transaction_id"], "fruit2")
        callback = raw.replace("load\t0\n", "load\t0\nlog\t41\tphase=1\ttx=fruit1\tbytes=aa\n")
        self.assertEqual(convert_native(callback, SOURCE)[0]["callback_logs"][0]["message_hex"], "aa")
        self.assertNotEqual(convert_native(callback, SOURCE)[0]["stored_messages"][0]["message_hex"], "aa")
        # Empty stored bytes are valid; malformed hex and mutated identity/phase are not.
        empty = raw.replace("\t41\t1\t66\n", "\t41\t1\t\n", 1)
        self.assertEqual(convert_native(empty, SOURCE)[0]["stored_messages"][1]["message_hex"], "")
        for bad in (raw.replace("\t41\t1\t00ff", "\t41\t1\t0gff"),
                    raw.replace("fruit1\t41\t1", "wrong\t41\t1"),
                    raw.replace("\t41\t1\t00ff", "\t41\t-1\t00ff")):
            with self.assertRaises(ValueError):
                convert_native(bad, SOURCE)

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
