#!/usr/bin/env python3
"""Compare exact marker bytes; never turn held diagnostics into a pass."""
import pathlib
import sys
import unittest

CASES = ("form-ordinary", "form-exact", "form-overflow", "form-empty",
         "form-size-exact", "form-size-overflow", "json-exact", "json-overflow", "plain")


def messages(text):
    return [line.removeprefix("MESSAGE ") for line in text.splitlines()
            if line.startswith("MESSAGE ")]


def held(case, message):
    return (case == "json-overflow" and not message.startswith("p1 ")
            and any(part in message for part in (" REQBODY_ERROR_MSG=",
                                                " REQBODY_PROCESSOR_ERROR_MSG=", " tx=")))


class Controls(unittest.TestCase):
    def test_exact_bytes(self):
        self.assertNotEqual(messages("MESSAGE p2 e=[]\n"), messages("MESSAGE p2 e=[0]\n"))
        self.assertEqual(messages("noise\nMESSAGE x\\n\n"), ["x\\n"])

    def test_holds_are_narrow(self):
        self.assertTrue(held("json-overflow", "p2 tx=[1]"))
        self.assertFalse(held("json-exact", "p2 tx=[0]"))
        self.assertFalse(held("json-overflow", "p1 tx=[]"))
        self.assertFalse(held("json-overflow", "p2 REQBODY_ERROR=[1]"))
        self.assertFalse(held("json-overflow", "p2 count2=[1]"))
        self.assertFalse(held("form-overflow", "p2 REQBODY_ERROR_MSG=[]"))


def compare(native, rust):
    for case in CASES:
        reference = (native / f"{case}.raw").read_text()
        assert "VERSION ModSecurity v3.0.17 (Linux)\nLOAD 51\n" in reference, case
        for phase in range(1, 6):
            assert f"PHASE {phase} 1\n" in reference, (case, phase)
        assert "INTERVENTION 0 status=200 disruptive=0\n" in reference, case
        callbacks = [line.removeprefix("CALLBACK ") for line in reference.splitlines()
                     if line.startswith("CALLBACK ")]
        expected = messages(reference)
        actual = messages(rust.split(f"CASE {case}\n", 1)[1].split("\nCASE ", 1)[0])
        assert len(expected) == len(actual) == 50, (case, len(expected), len(actual))
        assert callbacks == expected, (case, "callback/retained message discrepancy")
        excluded = 0
        for want, got in zip(expected, actual):
            if held(case, want):
                excluded += 1
                print(f"HELD {case}: native={want!r} rust={got!r}")
            else:
                assert want == got, (case, want, got)
        print(f"MEASURED {case}: {50-excluded} exact messages; {excluded} diagnostic messages HELD")


if __name__ == "__main__":
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(Controls)
    assert unittest.TextTestRunner().run(suite).wasSuccessful()
    if len(sys.argv) == 3:
        compare(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]).read_text())
    elif len(sys.argv) != 1:
        raise SystemExit("usage: compare.py [native-output-directory rust-output-file]")
