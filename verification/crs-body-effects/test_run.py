import unittest
from run import parse

class StreamTests(unittest.TestCase):
    valid = b"CONFIG\ttrue\t8\nSUBMIT\tpear\t4\t0\nPHASE\tpear\ttrue\ttrue\ttrue\ttrue\ttrue\nVALUE\tpear\tRESPONSE_BODY\t70656172\nVALUE\tpear\tTX:outbound_anomaly_score\t-\n"

    def test_known_answer_and_distinct_empty(self):
        rows = parse(self.valid, ["pear"])
        self.assertEqual(rows[("VALUE", "pear", "RESPONSE_BODY")][-1], "70656172")
        empty = parse(self.valid.replace(b"70656172", b""), ["pear"])
        absent = parse(self.valid.replace(b"70656172", b"-"), ["pear"])
        self.assertNotEqual(empty, absent)

    def test_fault_controls(self):
        for raw in [b"", self.valid + b"CONFIG\ttrue\t8\n", self.valid.replace(b"70656172", b"zz"), self.valid.replace(b"pear", b"apple", 1), self.valid.replace(b"true\ttrue\ttrue\ttrue\ttrue", b"true\tfalse"), self.valid.replace(b"VALUE\tpear\tTX:outbound_anomaly_score\t-\n", b"")]:
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                parse(raw, ["pear"])

    def test_mismatch_not_hidden(self):
        self.assertNotEqual(parse(self.valid, ["pear"]), parse(self.valid.replace(b"\t4\t0", b"\t3\t0"), ["pear"]))

if __name__ == "__main__":
    unittest.main()
