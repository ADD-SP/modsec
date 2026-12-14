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

    def test_indeterminate_fixture_escape_is_not_guessed(self):
        self.assertTrue(replay.has_indeterminate(r"\xG1"))
        self.assertEqual(replay.upstream_json2bin(r"\xG1"), r"\xG1")

if __name__ == "__main__":
    unittest.main()
