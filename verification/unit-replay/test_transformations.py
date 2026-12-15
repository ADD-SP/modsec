"""Known-answer checks for fixture escape decoding and exact transformation bytes."""
import hashlib
import importlib.util
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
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

if __name__ == "__main__":
    unittest.main()
