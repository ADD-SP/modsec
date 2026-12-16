"""Bounded metadata-only controls for the fixed startup declaration bridge."""
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import fixed_declaration as fd


class FixedDeclarationTests(unittest.TestCase):
    def setUp(self):
        base = Path(__file__).parent
        self.profile = base / "fixed-startup-profile.conf"
        self.inventory = json.loads((base / "initial-profile-manifest.json").read_text())

    def test_real_checkout_declaration_binds_without_source_reads(self):
        report = fd.verify(self.profile, self.inventory)
        self.assertEqual(report["profile"]["length"], 2165)
        self.assertEqual(report["profile"]["sha256"], fd.EXPECTED_SHA256)
        self.assertEqual(len(report["inventory_declaration"]["ordered_file_digests"]), 28)
        self.assertEqual(report["native_source_reads"], "unavailable")
        self.assertTrue(report["other_declarations"]["generated_root"]["distinct_from_measured_fixed_profile"])

    def test_incomplete_inconsistent_and_reordered_inventory_fail(self):
        for change in ("missing", "digest", "order"):
            data = copy.deepcopy(self.inventory)
            if change == "missing":
                data["sources"].pop(next(iter(data["sources"])))
            elif change == "digest":
                data["sources"][next(iter(data["sources"]))] = "0" * 64
            else:
                data["ordered_includes"][0], data["ordered_includes"][1] = data["ordered_includes"][1], data["ordered_includes"][0]
            with self.subTest(change=change), self.assertRaises(ValueError):
                fd.verify(self.profile, data)

    def test_changed_profile_digest_order_and_settings_fail(self):
        raw = self.profile.read_bytes()
        for mutated in (raw.replace(b"13107200", b"13107201"), raw.replace(b"REQUEST-901", b"REQUEST-905")):
            path = self.profile.parent / ".fixed-declaration-mutant"
            try:
                path.write_bytes(mutated)
                with self.assertRaises(ValueError):
                    fd.verify(path, self.inventory)
            finally:
                path.unlink(missing_ok=True)

    def test_untrusted_provenance_and_generated_root_are_not_conflated(self):
        result = fd.verify(self.profile, self.inventory, {"generated_profile_sha256": "f" * 64})
        self.assertIn("unavailable", result["provenance"]["availability"])
        self.assertNotEqual(result["profile"]["sha256"], result["other_declarations"]["generated_root"]["sha256"])
        self.assertTrue(result["other_declarations"]["generated_root"]["distinct_from_measured_fixed_profile"])
        self.assertEqual(result["actual_load"], "not established")
        self.assertEqual(fd.verify(self.profile, self.inventory)["other_declarations"]["generated_root"]["distinct_from_measured_fixed_profile"], "unavailable")
        with self.assertRaisesRegex(ValueError, "misattributes"):
            fd.verify(self.profile, self.inventory, {"generated_profile_sha256": fd.EXPECTED_SHA256})

    def test_public_cli_rejects_selectable_paths(self):
        # A caller must not redirect the production entry point to arbitrary files.
        cli = Path(fd.__file__)
        with tempfile.TemporaryDirectory() as directory:
            mutant = Path(directory) / "profile.conf"
            mutant.write_text("not the approved profile")
            proc = subprocess.run(
                [sys.executable, str(cli), "--profile", str(mutant)],
                capture_output=True, text=True, check=False)
        self.assertNotEqual(proc.returncode, 0)
        self.assertNotIn('"sha256":', proc.stdout)


if __name__ == "__main__":
    unittest.main()
