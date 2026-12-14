"""Known-answer smoke tests for the unmodified v3.0.17 public C++ API."""
from __future__ import annotations

import shlex
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).parent


class NativeRunnerTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.tmp = tempfile.TemporaryDirectory()
        cls.binary = Path(cls.tmp.name) / "native_runner"
        flags = subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"], text=True)
        subprocess.run(["c++", "-std=c++17", str(ROOT / "native_runner.cpp"), "-o", str(cls.binary),
                        *shlex.split(flags)], check=True)

    @classmethod
    def tearDownClass(cls) -> None:
        cls.tmp.cleanup()

    def run_rules(self, rules: str, method: str = "GET") -> subprocess.CompletedProcess[str]:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "known.conf"
            path.write_text(rules)
            return subprocess.run([str(self.binary), str(path), method], text=True, capture_output=True)

    def test_match_logs_exact_identifier_and_disrupts(self) -> None:
        result = self.run_rules('''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:910001,phase:1,deny,status:403,log,msg:'known match'"
''', "POST")
        self.assertEqual(result.returncode, 0, result.stderr)
        # Rule log messages are exposed by the public Transaction message list;
        # the server callback is for engine/server diagnostics, not audit events.
        self.assertNotIn("log\t", result.stdout)
        self.assertIn("rule\t910001\tphase=1", result.stdout)
        self.assertIn("intervention=1\tstatus=403", result.stdout)
        self.assertEqual(result.stdout.count("rule\t"), 1)

    def test_nonmatch_has_no_rule_identifier_or_log(self) -> None:
        result = self.run_rules('''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:910002,phase:1,deny,status:403,log,msg:'known match'"
''', "GET")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("log\t", result.stdout)
        self.assertNotIn("rule\t", result.stdout)
        self.assertIn("intervention=0", result.stdout)

    def test_supplied_header_is_forwarded_and_default_is_not_substituted(self) -> None:
        rules = '''SecRuleEngine On
SecRule REQUEST_HEADERS:X-Control "@streq synthetic-value" "id:910004,phase:1,pass,log,msg:'header observed'"
'''
        supplied = self.run_rules(rules, "GET")
        # Host is still absent unless supplied; explicit control uses a small
        # dedicated invocation because the runner accepts ordered name/value pairs.
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "header.conf"; path.write_text(rules)
            present = subprocess.run([str(self.binary), str(path), "GET", "/", "X-Control", "synthetic-value"], text=True, capture_output=True)
        self.assertEqual(supplied.returncode, 0, supplied.stderr)
        self.assertNotIn("rule\t910004", supplied.stdout)
        self.assertIn("rule\t910004", present.stdout)

    def test_nolog_match_is_not_emitted_to_callback(self) -> None:
        result = self.run_rules('''SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:910003,phase:1,pass,nolog,msg:'suppressed'"
''', "POST")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("log\t", result.stdout)
        self.assertNotIn("rule\t", result.stdout)
        self.assertIn("intervention=0", result.stdout)

    def test_invalid_rules_fail_load(self) -> None:
        result = self.run_rules("this is not a SecLang directive\n")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("profile_load_failed", result.stderr)


if __name__ == "__main__":
    unittest.main()
