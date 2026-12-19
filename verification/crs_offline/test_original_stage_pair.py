import hashlib
import json
import tempfile
import subprocess
import unittest
from types import SimpleNamespace
from unittest.mock import patch
from pathlib import Path

from original_stage_pair import (SourceError, _expectation_result, materialize_test,
                                 read_inventory, run as run_stage_pair)
from paired_report import _assertions
from inventory import inventory as generate_inventory


def stage(index, source_input, expectation=None, expectation_present=True):
    return {"ordinal": index,
            "identity": {"path": "fixture.yaml", "sha256": "a" * 64,
                         "ordinal": 0, "stage_ordinal": index},
            "input": source_input, "expectation": expectation,
            "expectation_present": expectation_present}


class OriginalStagePairTests(unittest.TestCase):
    def test_snapshot_rejects_stale_inputs_and_ordered_record_changes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture = root / "fixture.yaml"
            fixture.write_text("tests:\n  - test_id: first\n    stages:\n      - input: {method: GET, uri: /one}\n")
            manifest = root / "inventory.json"
            original = generate_inventory(root)
            manifest.write_text(json.dumps(original))
            snapshot = __import__("original_stage_pair").InventorySnapshot(
                manifest, root, hashlib.sha256(manifest.read_bytes()).hexdigest())
            snapshot.select(root, "fixture.yaml", 0)
            fixture.write_text(fixture.read_text() + "# changed\n")
            with self.assertRaisesRegex(SourceError, "changed"):
                __import__("original_stage_pair").InventorySnapshot(
                    manifest, root, hashlib.sha256(manifest.read_bytes()).hexdigest())
            fixture.write_text("tests:\n  - test_id: first\n    stages:\n      - input: {method: GET, uri: /one}\n")
            changed = generate_inventory(root)
            changed["files"][0]["tests"][0]["stages"][0]["expectation"] = {"status": 403}
            manifest.write_text(json.dumps(changed))
            with self.assertRaises(SourceError):
                __import__("original_stage_pair").InventorySnapshot(
                    manifest, root, hashlib.sha256(manifest.read_bytes()).hexdigest())

    def test_fabricated_snapshot_cannot_bypass_full_tree_validation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "fixture.yaml").write_text("tests:\n  - test_id: first\n    stages:\n      - input: {method: GET, uri: /one}\n")
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(generate_inventory(root)))
            module = __import__("original_stage_pair")
            snapshot = module.InventorySnapshot.__new__(module.InventorySnapshot)
            snapshot.inventory = json.loads(manifest.read_text())
            snapshot.current_rows = {}
            snapshot.manifest_sha256 = hashlib.sha256(manifest.read_bytes()).hexdigest()
            snapshot.root = root
            with self.assertRaisesRegex(SourceError, "snapshot is stale"):
                read_inventory(manifest, root, "fixture.yaml", 0, snapshot=snapshot)

    def test_valid_snapshot_reuses_full_tree_validation_and_selected_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "fixture.yaml").write_text("tests:\n  - test_id: first\n    stages:\n      - input: {method: GET, uri: /one}\n")
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(generate_inventory(root)))
            snapshot = __import__("original_stage_pair").InventorySnapshot(
                manifest, root, hashlib.sha256(manifest.read_bytes()).hexdigest())
            _, selected = read_inventory(manifest, root, "fixture.yaml", 0, snapshot=snapshot)
            self.assertEqual(selected["stages"][0]["input"], {"method": "GET", "uri": "/one"})

    def test_snapshot_rejects_field_reassignment_and_nested_content_mutation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "fixture.yaml").write_text(
                "tests:\n  - test_id: first\n    stages:\n      - input: {method: GET, uri: /one}\n")
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(generate_inventory(root)))
            module = __import__("original_stage_pair")

            def fresh():
                return module.InventorySnapshot(manifest, root,
                    hashlib.sha256(manifest.read_bytes()).hexdigest())

            for field, replacement in (("inventory", {}), ("current_rows", {}),
                                       ("manifest_sha256", "0" * 64), ("root", Path("/tmp"))):
                snapshot = fresh()
                with self.subTest(field=field), self.assertRaises(AttributeError):
                    setattr(snapshot, field, replacement)

            snapshot = fresh()
            for tree in (snapshot.current_rows["fixture.yaml"], snapshot.inventory["files"][0]):
                with self.assertRaises(TypeError):
                    tree["tests"][0]["stages"][0]["input"]["uri"] = "/tampered"
                with self.assertRaises(TypeError):
                    tree["tests"][0]["stages"][0]["identity"]["ordinal"] = 9
                with self.assertRaises(TypeError):
                    tree["tests"][0]["stages"][0] = {}
            with self.assertRaises(AttributeError):
                del snapshot._sealed
            _, selected = read_inventory(manifest, root, "fixture.yaml", 0, snapshot=snapshot)
            selected["stages"][0]["input"]["uri"] = "/local-copy"
            _, selected_again = read_inventory(manifest, root, "fixture.yaml", 0, snapshot=snapshot)
            self.assertEqual(selected_again["stages"][0]["input"]["uri"], "/one")


    def test_repeated_selection_does_not_rewalk_or_rehash_inventory(self):
        import original_stage_pair as module
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for i in range(12):
                (root / f"f{i:02}.yaml").write_text(
                    "tests:\n  - test_id: first\n    stages:\n"
                    f"      - input: {{method: GET, uri: /{i}}}\n")
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(generate_inventory(root)))
            digest = hashlib.sha256(manifest.read_bytes()).hexdigest()
            reads = []
            real_read = Path.read_bytes

            def read(path):
                reads.append(path)
                return real_read(path)

            with (patch("inventory.inventory", wraps=generate_inventory) as generate,
                  patch.object(module, "_freeze", wraps=module._freeze) as freeze,
                  patch.object(module.json, "dumps", wraps=json.dumps) as serialize,
                  patch.object(module.json, "loads", wraps=json.loads) as parse,
                  patch.object(module.hashlib, "sha256", wraps=hashlib.sha256) as hash_bytes,
                  patch.object(Path, "read_bytes", read)):
                snapshot = module.InventorySnapshot(manifest, root, digest)
                baseline = (freeze.call_count, serialize.call_count, parse.call_count,
                            hash_bytes.call_count, len(reads))
                # Two shards share exactly the same capability in one batch.
                for shard in (range(0, 12, 2), range(1, 12, 2)):
                    for i in shard:
                        loaded, selected = read_inventory(
                            manifest, root, f"f{i:02}.yaml", 0, snapshot=snapshot)
                        self.assertIs(loaded, snapshot.inventory)
                        self.assertEqual(selected["stages"][0]["input"]["uri"], f"/{i}")
                self.assertEqual(generate.call_count, 1)
                self.assertEqual((freeze.call_count, serialize.call_count, parse.call_count), baseline[:3])
                self.assertEqual(hash_bytes.call_count - baseline[3], 12)
                self.assertEqual(reads[baseline[4]:], [root / f"f{i:02}.yaml"
                    for i in (*range(0, 12, 2), *range(1, 12, 2))])

    def test_snapshot_detaches_parser_aliases_and_rejects_non_json_values(self):
        import original_stage_pair as module
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "fixture.yaml").write_text(
                "tests:\n  - test_id: first\n    stages:\n      - input: {uri: /one}\n")
            current = generate_inventory(root)
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(current))
            digest = hashlib.sha256(manifest.read_bytes()).hexdigest()
            with patch("inventory.inventory", return_value=current):
                snapshot = module.InventorySnapshot(manifest, root, digest)
            # A caller retaining the parser result cannot change frozen rows.
            current["files"][0]["tests"][0]["stages"][0]["input"]["uri"] = "/changed"
            _, selected = snapshot.select(root, "fixture.yaml", 0)
            self.assertEqual(selected["stages"][0]["input"]["uri"], "/one")
            # Do not silently preserve mutable values from non-JSON YAML tags.
            current["files"][0]["tests"][0]["stages"][0]["input"]["uri"] = {"mutable"}
            with (patch("inventory.inventory", return_value=current),
                  self.assertRaisesRegex(SourceError, "non-JSON value.*set")):
                module.InventorySnapshot(manifest, root, digest)

    def test_new_batch_revalidates_file_set_and_missing_manifest_fails_closed(self):
        import original_stage_pair as module
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture = root / "fixture.yaml"
            fixture.write_text("tests:\n  - test_id: first\n    stages:\n      - input: {uri: /one}\n")
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(generate_inventory(root)))
            digest = hashlib.sha256(manifest.read_bytes()).hexdigest()
            snapshot = module.InventorySnapshot(manifest, root, digest)
            extra = root / "extra.yaml"
            extra.write_bytes(fixture.read_bytes())
            with self.assertRaisesRegex(SourceError, "file set"):
                module.InventorySnapshot(manifest, root, digest)
            extra.unlink()
            fixture.unlink()
            with self.assertRaisesRegex(SourceError, "file set"):
                module.InventorySnapshot(manifest, root, digest)
            manifest.unlink()
            with self.assertRaisesRegex(SourceError, "version input unavailable"):
                snapshot.select(root, "fixture.yaml", 0)

    def test_snapshot_version_guards_fail_closed(self):
        import original_stage_pair as module
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "fixture.yaml"
            source.write_text("tests:\n  - test_id: first\n    stages:\n      - input: {uri: /one}\n")
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(generate_inventory(root)))
            digest = hashlib.sha256(manifest.read_bytes()).hexdigest()
            snapshot = module.InventorySnapshot(manifest, root, digest)
            with self.assertRaisesRegex(SourceError, "source root changed"):
                snapshot.select(root / "other", "fixture.yaml", 0)
            for path, ordinal in (("missing.yaml", 0), ("fixture.yaml", -1), ("fixture.yaml", True)):
                with self.subTest(path=path, ordinal=ordinal), self.assertRaises(SourceError):
                    snapshot.select(root, path, ordinal)
            with self.assertRaisesRegex(SourceError, "stale"):
                read_inventory(manifest, root, "fixture.yaml", 0, "0" * 64, snapshot=snapshot)
            # Same-size in-place edit with mtime restored still changes ctime.
            import os
            stat = manifest.stat()
            import time
            time.sleep(0.02)  # separate filesystem timestamp ticks
            manifest.write_bytes(manifest.read_bytes().replace(b"/one", b"/two"))
            os.utime(manifest, ns=(stat.st_atime_ns, stat.st_mtime_ns))
            with self.assertRaisesRegex(SourceError, "stale"):
                read_inventory(manifest, root, "fixture.yaml", 0, snapshot=snapshot)
            manifest.write_text(json.dumps(generate_inventory(root)))
            snapshot = module.InventorySnapshot(manifest, root,
                hashlib.sha256(manifest.read_bytes()).hexdigest())
            # Do not edit the repository quarantine: simulate a changed version guard.
            real_version = module._file_version
            def version(path):
                value = real_version(path)
                return (*value[:-1], value[-1] + 1) if path == snapshot._quarantine_path else value
            with patch.object(module, "_file_version", side_effect=version):
                with self.assertRaisesRegex(SourceError, "stale"):
                    snapshot.select(root, "fixture.yaml", 0)
            source.write_text(source.read_text() + "# stale\n")
            with self.assertRaisesRegex(SourceError, "source bytes"):
                snapshot.select(root, "fixture.yaml", 0)
            # Every new batch validates even unselected/new files.
            with self.assertRaisesRegex(SourceError, "changed"):
                module.InventorySnapshot(manifest, root,
                    hashlib.sha256(manifest.read_bytes()).hexdigest())

    def test_full_validation_rejects_identity_order_and_expectation_changes(self):
        import original_stage_pair as module
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "fixture.yaml").write_text(
                "tests:\n  - test_id: first\n    stages:\n"
                "      - input: {uri: /one}\n      - input: {uri: /two}\n"
                "  - test_id: second\n    stages:\n      - input: {uri: /three}\n")
            original = generate_inventory(root)
            manifest = root / "inventory.json"
            def changed(kind):
                value = json.loads(json.dumps(original))
                tests = value["files"][0]["tests"]
                stages = tests[0]["stages"]
                if kind == "test_order": tests.reverse()
                elif kind == "stage_order": stages.reverse()
                elif kind == "identity": stages[0]["identity"]["sha256"] = "0" * 64
                elif kind == "expectation": stages[0]["expectation"] = {"status": 403}
                elif kind == "presence": stages[0]["expectation_present"] = True
                elif kind == "duplicate": value["files"].append(value["files"][0])
                return value
            for kind in ("test_order", "stage_order", "identity", "expectation", "presence", "duplicate"):
                manifest.write_text(json.dumps(changed(kind)))
                with self.subTest(kind=kind), self.assertRaises(SourceError):
                    module.InventorySnapshot(manifest, root,
                        hashlib.sha256(manifest.read_bytes()).hexdigest())

    def test_exact_quarantine_and_dependent_stage_order_are_preserved(self):
        import original_stage_pair as module
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture = root / "fixture.yaml"
            fixture.write_text(
                "tests:\n  - test_id: first\n    stages:\n"
                "      - input: {uri: /one}\n      - input: {uri: /dependent}\n"
                "  - test_id: sibling\n    stages:\n      - input: {uri: /sibling}\n")
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(generate_inventory(root)))
            source_digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
            quarantine_bytes = json.dumps({"identities": [{"path": "fixture.yaml",
                "ordinal": 0, "sha256": source_digest, "stage_ordinal": 1}]}).encode()
            real_read = Path.read_bytes
            quarantine_path = Path(module.__file__).with_name("disputed_inventory_identities.json")
            def read(path):
                return quarantine_bytes if path == quarantine_path else real_read(path)
            with (patch.object(Path, "read_bytes", read),
                  patch.object(module, "DISPUTED_IDENTITIES_SHA256",
                               hashlib.sha256(quarantine_bytes).hexdigest())):
                snapshot = module.InventorySnapshot(manifest, root,
                    hashlib.sha256(manifest.read_bytes()).hexdigest())
                with self.assertRaisesRegex(SourceError, "quarantined.*stage 1"):
                    snapshot.select(root, "fixture.yaml", 0)
                inventory, sibling = snapshot.select(root, "fixture.yaml", 1)
                self.assertEqual(sibling["test_id"], "sibling")
                # The blocked stage and its predecessor remain in the inventory,
                # not removed or counted as completed observations.
                self.assertEqual(len(inventory["files"][0]["tests"][0]["stages"]), 2)
                self.assertEqual(inventory["stage_input_count"], 3)

    @unittest.skipUnless(Path("/opt/modsecurity-3.0.17").is_dir(),
                         "requires pinned local ModSecurity 3.0.17")
    def test_synthetic_receipt_dispatch_uses_real_rust_and_native_clients(self):
        """Offline synthetic KAT: actual paired clients, controlled host response."""
        repo = Path(__file__).resolve().parents[2]
        rust = repo / "target/debug/modsec-explicit-execution"
        stage_runner = repo / "target/debug/modsec-unit-replay"
        self.assertTrue(rust.is_file())
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture = root / "fixture.yaml"
            fixture.write_text("synthetic local KAT\n")
            manifest = root / "inventory.json"
            selected = {"identity": {"path": "fixture.yaml", "sha256":
                        hashlib.sha256(fixture.read_bytes()).hexdigest(), "ordinal": 0},
                        "test_id": "actual-clients-kat", "stages": [{
                            "identity": {"path": "fixture.yaml", "sha256": "a" * 64,
                                         "ordinal": 0, "stage_ordinal": 0},
                            "input": {"method": "GET", "uri": "/known", "version": "HTTP/1.1",
                                      "response_status": 200, "response_headers": [],
                                      "response_body": ""},
                            "expectation": {"log": {"no_expect_ids": [999]}},
                            "expectation_present": True}]}
            manifest.write_text("{}\n")
            profile = root / "profile.conf"
            profile.write_text("SecRuleEngine On\n")
            receipt = root / "receipt.json"
            receipt.write_text(json.dumps({"status": "materialized",
                "effective_profile_path": str(profile.resolve()),
                "effective_profile_sha256": hashlib.sha256(profile.read_bytes()).hexdigest(),
                "tree_fingerprint": "b" * 64}))
            native = root / "native"
            compile_result = subprocess.run(
                ["g++", "-std=c++17", str(repo / "verification/crs_offline/explicit_native.cpp"),
                 "-o", str(native), *subprocess.check_output(
                     ["pkg-config", "--cflags", "--libs", "modsecurity"], text=True).split()],
                capture_output=True, text=True, check=False)
            self.assertEqual(compile_result.returncode, 0, compile_result.stderr)
            from types import SimpleNamespace as ResponseMaterialization
            with (patch("original_stage_pair.read_inventory", return_value=({}, selected)),
                  patch("original_stage_pair.materialize_response", return_value=ResponseMaterialization(
                      status=200, headers=(), body=b"", source="synthetic-controlled-local-fixture",
                      unsupported=(), errors=())),
                  patch("original_stage_pair.inspect_source_provenance", return_value={
                      "git_verified": True, "deterministic_tree_sha256": "c" * 64,
                      "manifest_file_count": 1})):
                result = run_stage_pair(manifest, root, "fixture.yaml", 0, rust, native,
                                        root / "out", profile, stage_runner, receipt)
            clients = result["pair_report"]["clients"]
            self.assertEqual(clients["rust"]["dispatch"], "observed")
            self.assertEqual(clients["native"]["dispatch"], "observed")
            self.assertEqual(result["paired_actual_stage_count"], 1)
            self.assertEqual(result["stage_count"], 1)
            self.assertEqual(result["host_receipt"]["effective_profile_sha256"],
                             hashlib.sha256(profile.read_bytes()).hexdigest())

    def test_receipt_bound_controlled_positive_dispatch_counts_only_dispatched_stage(self):
        """Controlled KAT: exercise run's dispatch/report path with transport doubles.

        This is deliberately not a CRS/host compatibility observation. The
        response materializer, paired clients, and stage runner are doubles;
        the KAT only proves that one fully representable synthetic stage flows
        through the receipt-bound interface and is counted once.
        """
        phases = ["CONNECTION", "REQUEST_HEADERS", "REQUEST_BODY", "RESPONSE_HEADERS",
                  "RESPONSE_BODY", "LOGGING"]
        identity = {"path": "fixture.yaml", "sha256": "a" * 64,
                    "ordinal": 0, "stage_ordinal": 0}
        source_input = {"method": "GET", "uri": "/known", "version": "HTTP/1.1",
                        "response_status": 200, "response_headers": [], "response_body": ""}
        selected = {"identity": {"path": "fixture.yaml", "sha256": "a" * 64,
                                  "ordinal": 0}, "test_id": "controlled-kat",
                    "stages": [{"identity": identity, "input": source_input,
                                "expectation": {"log": {"no_expect_ids": [999]}},
                                "expectation_present": True}]}
        snapshots = [{"phase": phase, "ids": [], "count": 0} for phase in phases]
        producer_rows = [{"phases": phases, "snapshots": snapshots}]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "fixture.yaml").write_text("controlled fixture\n")
            manifest = root / "inventory.json"
            manifest.write_text("{}\n")
            profile = root / "profile.conf"
            profile.write_text("SecRuleEngine On\n")
            profile_digest = hashlib.sha256(profile.read_bytes()).hexdigest()
            receipt = root / "receipt.json"
            receipt.write_text(json.dumps({"status": "materialized",
                "effective_profile_path": str(profile.resolve()),
                "effective_profile_sha256": hashlib.sha256(profile.read_bytes()).hexdigest(),
                "tree_fingerprint": "b" * 64}))
            output = root / "out"

            def fake_execute(_raw, pair_dir, _rust, _native, _profile):
                pair_dir.mkdir()
                report = {"records": [{"identity": identity, "dispatch": "observed"}],
                    "clients": {"rust": {"dispatch": "observed", "stdout": {"base64": ""}},
                                "native": {"dispatch": "observed", "stdout": {"base64": ""}}},
                    "source_snapshot_unchanged": True, "full_crs_graph_selected": True,
                    "rust_read_receipts": {"status": "observed"},
                    "native_read_receipts": "observed",
                    "host_response_evidence": {"0": {"status": "verified"}}}
                (pair_dir / "report.json").write_text(json.dumps(report))

            def fake_stage_runner(*_args, **_kwargs):
                return SimpleNamespace(stdout=b"controlled stage\n", stderr=b"", returncode=0)

            with (patch("original_stage_pair.read_inventory", return_value=({}, selected)),
                  patch("original_stage_pair.materialize_response", return_value=SimpleNamespace(
                      status=200, headers=(), body=b"", source="controlled-transport-double",
                      unsupported=(), errors=())),
                  patch("original_stage_pair.execute", side_effect=fake_execute),
                  patch("original_stage_pair.parse_stored_snapshots", return_value=producer_rows),
                  patch("original_stage_pair.subprocess.run", side_effect=fake_stage_runner),
                  patch("original_stage_pair.subprocess.check_output", return_value="d" * 40),
                  patch("original_stage_pair.assess_stage_output", return_value={
                      "complete": True, "stored_log_ids": {0: []}, "ordered_phase_outcomes": []}),
                  patch("original_stage_pair.inspect_source_provenance", return_value={
                      "git_verified": True, "deterministic_tree_sha256": "c" * 64,
                      "manifest_file_count": 1})):
                result = run_stage_pair(manifest, root, "fixture.yaml", 0, Path("rust"),
                    Path("native"), output, profile, Path("runner"), receipt)

        self.assertEqual(result["host_receipt"]["effective_profile_sha256"],
                         profile_digest)
        self.assertEqual(result["stage_count"], 1)
        self.assertEqual(result["paired_actual_stage_count"], 1)
        self.assertEqual(result["pair_report"]["records"][0]["dispatch"], "observed")
        self.assertEqual(result["engine_stage"]["status"], "observed")
        self.assertNotIn("effective_host_claim", result)
        self.assertEqual(result["observations"][0]["original_assertions"]["rust"]["outcome"], "pass")

    def test_receipt_binding_kats_valid_stale_unrelated_and_absent(self):
        """A receipt binds profile configuration only; it never asserts live host facts."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "fixture.yaml"
            source.write_text("tests:\n  - test_id: 1\n    stages:\n      - input:\n          method: GET\n          uri: /\n")
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(generate_inventory(root)))
            profile = root / "profile.conf"
            profile.write_text("SecRuleEngine On\n")
            receipt = root / "receipt.json"

            def write_receipt(path=profile):
                raw = path.resolve()
                payload = {"status": "materialized", "effective_profile_path": str(raw),
                           "effective_profile_sha256": hashlib.sha256(raw.read_bytes()).hexdigest(),
                           "tree_fingerprint": "a" * 64}
                receipt.write_text(json.dumps(payload))

            write_receipt()
            # The source's default response/transport details are not represented by
            # this fixture; execution is correctly held, while receipt binding is KAT'd.
            selected = {"identity": {"sha256": hashlib.sha256(source.read_bytes()).hexdigest()},
                        "stages": [{"identity": {"path": "fixture.yaml", "sha256": "a" * 64,
                                                  "ordinal": 0, "stage_ordinal": 0},
                                    "input": {"method": "GET", "uri": "/"},
                                    "expectation": None, "expectation_present": False}]}
            with patch("original_stage_pair.read_inventory", return_value=({}, selected)):
                valid = run_stage_pair(manifest, root, "fixture.yaml", 0, Path("rust"),
                                       Path("native"), root / "valid", profile, Path("runner"), receipt)
            self.assertEqual(valid["host_receipt"]["effective_profile_sha256"],
                             hashlib.sha256(profile.read_bytes()).hexdigest())
            self.assertIsNot(valid.get("effective_host_claim"), True)
            self.assertEqual(valid["observations"][0]["dispatch"], "executed_but_observation_unavailable")
            self.assertTrue(valid["paired_actual_stage_count"] == 0)

            stale_profile = root / "stale.conf"
            stale_profile.write_text("SecRuleEngine Off\n")
            with self.assertRaisesRegex(SourceError, "absent or invalid"):
                run_stage_pair(manifest, root, "fixture.yaml", 0, Path("rust"),
                               Path("native"), root / "stale", profile, Path("runner"),
                               root / "missing.json")
            write_receipt(stale_profile)
            with self.assertRaisesRegex(SourceError, "stale or unrelated"):
                run_stage_pair(manifest, root, "fixture.yaml", 0, Path("rust"),
                               Path("native"), root / "unrelated", profile, Path("runner"), receipt)
            with patch("original_stage_pair.read_inventory", return_value=({}, selected)):
                absent = run_stage_pair(manifest, root, "fixture.yaml", 0, Path("rust"),
                                        Path("native"), root / "absent", profile, Path("runner"))
            self.assertIsNone(absent["host_receipt"])
            self.assertEqual(absent["paired_actual_stage_count"], 0)

    def test_materializes_ftw_defaults_and_albedo_response_without_mutating_original(self):
        source_input = {"method": "GET", "uri": "/ordinary", "version": "HTTP/1.1",
                        "headers": {"Z-Header": "last", "A-Header": "first"}}
        test = {"stages": [stage(0, source_input, {"log": {"no_expect_ids": [911100]}})]}
        records, details, stage_wire, bridge_case = materialize_test(test)
        self.assertEqual(len(records), 1)
        self.assertTrue(records[0]["request_prefix"])
        self.assertEqual(details[0]["host_plan"]["source"], "albedo-0.3.0:server.handleDefault/non-reflection")
        self.assertIn("net_http_generated_headers_exact_values_and_order",
                      details[0]["host_plan"]["materialization_unsupported"])
        self.assertEqual(details[0]["host_plan"]["phases"], [
            "REQUEST_HEADERS", "RESPONSE_HEADERS", "RESPONSE_BODY", "LOGGING"])
        self.assertEqual(details[0]["dispatch"], "partial_request_prefix")
        self.assertIn("response_materialization_unsupported:net_http_generated_headers_exact_values_and_order",
                      details[0]["hold_reasons"])
        self.assertIn("response_materialization_unsupported:wire_framing_connection_and_date_timing",
                      details[0]["hold_reasons"])
        self.assertEqual(details[0]["source_input"], source_input)
        self.assertIn("connection_local_address_is_adapter_metadata", details[0]["setup_metadata"])
        self.assertNotIn("connection_local_address_is_adapter_metadata", details[0]["hold_reasons"])
        self.assertIsNone(bridge_case)
        self.assertEqual(stage_wire, b"")

    def test_later_stage_with_missing_prerequisite_state_is_held_not_prefix_dispatched(self):
        first = stage(0, {"method": "GET", "uri": "/first", "version": "HTTP/1.1"})
        later = stage(1, {"method": "GET", "uri": "/later", "version": "HTTP/1.1"})
        records, details, _, _ = materialize_test({"stages": [first, later]})
        self.assertEqual(len(records), 1)
        self.assertTrue(records[0]["request_prefix"])
        self.assertEqual([row["dispatch"] for row in details],
                         ["partial_request_prefix", "held"])
        self.assertIn("prior_stage_host_response_and_session_state_unavailable",
                      details[1]["hold_reasons"])

    def test_explicit_mismatching_response_is_preserved_in_engine_record(self):
        source_input = {"method": "GET", "uri": "/ordinary", "response_status": 503,
                        "response_headers": [["X-Actual", "yes"]], "response_body": "actual"}
        test = {"stages": [stage(0, source_input, {"status": 200})]}
        records, details, _, _ = materialize_test(test)
        self.assertEqual(len(records), 1)
        self.assertTrue(records[0]["request_prefix"])
        self.assertEqual(details[0]["dispatch"], "partial_request_prefix")
        self.assertEqual(details[0]["source_input"], source_input)
        self.assertEqual(details[0]["host_plan"]["status"], 503)
        downstream = _expectation_result({"status": 200}, True, [], details[0]["host_plan"]["status"])
        self.assertEqual(downstream[0]["result"], "held")
        self.assertNotEqual(downstream[0]["result"], "pass")

    def test_materializes_standard_post_defaults_and_retains_body(self):
        source_input = {"method": "POST", "uri": "/submit", "data": "x=1",
                        "headers": {"Content-Type": "application/x-www-form-urlencoded"}}
        test = {"stages": [stage(0, source_input)]}
        records, details, stage_wire, bridge_case = materialize_test(test)
        self.assertEqual(len(records), 1)
        self.assertTrue(records[0]["request_prefix"])
        self.assertIn("wire_framing_connection_and_date_timing",
                      details[0]["host_plan"]["materialization_unsupported"])
        self.assertEqual(details[0]["dispatch"], "partial_request_prefix")
        self.assertIsNone(bridge_case)
        self.assertEqual(stage_wire, b"")

    def test_unsupported_source_fields_are_held_without_execution_or_stage_drop(self):
        test = {"stages": [stage(0, {"method": "GET", "uri": "/", "oracle_hook": "no"})]}
        records, details, stage_wire, bridge_case = materialize_test(test)
        self.assertEqual(records, [])
        self.assertEqual(len(details), 1)
        self.assertEqual(details[0]["dispatch"], "held")
        self.assertIn("unsupported_input:oracle_hook", details[0]["hold_reasons"])
        self.assertIsNone(bridge_case)
        self.assertEqual(stage_wire, b"")

    def test_empty_expectations_and_unsupported_families_do_not_become_pass(self):
        self.assertEqual(_expectation_result({"log": {"no_expect_ids": []}}, True, [], 200)[0]["result"], "pass")
        result = _expectation_result({"status": 200, "response_contains": "ok"}, True, [], 200)
        self.assertEqual([item["result"] for item in result], ["held", "held"])
        self.assertEqual(_expectation_result(None, False, [], 200)[0]["result"], "held")

    def test_nonempty_plural_log_assertion_uses_complete_all_members_result(self):
        result = _assertions({"log": {"expect_ids": [911100]}}, [911100])
        self.assertEqual(len(result), 1)
        self.assertEqual(result[0]["disposition"], "passed")
        self.assertEqual(_assertions({"log": {"expect_ids": [911100, 911101]}}, [911100])[0]["disposition"], "failed")

    def test_source_binding_checks_manifest_hash_original_bytes_and_stage_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            original = b"tests:\n  - test_id: 1\n    stages:\n      - input:\n          method: GET\n          uri: /\n"
            digest = hashlib.sha256(original).hexdigest()
            (root / "fixture.yaml").write_bytes(original)
            inventory = generate_inventory(root)
            manifest = root / "inventory.json"
            manifest.write_text(json.dumps(inventory, ensure_ascii=False, indent=2) + "\n")
            loaded, selected = read_inventory(manifest, root, "fixture.yaml", 0,
                                               hashlib.sha256(manifest.read_bytes()).hexdigest())
            self.assertEqual(__import__("original_stage_pair")._thaw(loaded), inventory)
            self.assertEqual(selected["identity"]["ordinal"], 0)
            manifest.write_text(json.dumps({**inventory, "files": []}))
            with self.assertRaisesRegex(SourceError, "inventory SHA-256 mismatch"):
                read_inventory(manifest, root, "fixture.yaml", 0, "0" * 64)
            changed = json.dumps({**inventory, "files": []})
            manifest.write_text(changed)
            with self.assertRaisesRegex(SourceError, "file set differs"):
                read_inventory(manifest, root, "fixture.yaml", 0,
                               hashlib.sha256(changed.encode()).hexdigest())
            tampered = json.loads(json.dumps(inventory))
            tampered["files"][0]["tests"][0]["stages"][0]["input"]["uri"] = "/tampered"
            encoded = json.dumps(tampered, ensure_ascii=False, indent=2).encode() + b"\n"
            manifest.write_bytes(encoded)
            with self.assertRaisesRegex(SourceError, "input differs.*quarantined"):
                read_inventory(manifest, root, "fixture.yaml", 0,
                               hashlib.sha256(encoded).hexdigest())

    def test_yaml_literal_block_semantics_bind_without_normalization(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "fixture.yaml").write_text(
                "tests:\n  - test_id: 1\n    stages:\n      - input:\n          method: POST\n          uri: /\n          data: |\n            first\n\n            second\n")
            original_semantics = generate_inventory(root)
            original_semantics["files"][0]["tests"][0]["stages"][0]["input"]["data"] = "first\n\nsecond\n"
            encoded = json.dumps(original_semantics, ensure_ascii=False, indent=2).encode() + b"\n"
            manifest = root / "inventory.json"
            manifest.write_bytes(encoded)
            loaded, selected = read_inventory(
                manifest, root, "fixture.yaml", 0,
                hashlib.sha256(encoded).hexdigest())
            self.assertEqual(__import__("original_stage_pair")._thaw(loaded), original_semantics)
            self.assertEqual(selected["stages"][0]["input"]["data"],
                             "first\n\nsecond\n")


if __name__ == "__main__":
    unittest.main()
