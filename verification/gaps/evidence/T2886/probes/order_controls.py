#!/usr/bin/env python3
"""Known-answer and fault controls for the fixed inert native order probe."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

binary = str(Path(sys.argv[1]).resolve())
root = Path(__file__).resolve().parents[1] / "order-inputs"
results = []
for name, status, fruit in [
    ("multiple", 418, "seed"),
    ("post-setvar", 418, "apple"),
    ("pre-setvar", 418, "apple"),
    ("declared-post-setvar", 307, "apple"),
    ("two-redirects", 418, ""),
]:
    run = subprocess.run([binary, str(root / (name + ".conf"))],
                         capture_output=True, text=True, check=False)
    expected = []
    for method in ("GET", "POST", "GET"):
        if method == "GET":
            expected.extend([
                f"method=GET;phase=1;intervention=1;status={status};url=/fruit/pear;fruit={fruit};messages=1",
                f"id=288631;msg=fruit-{fruit};data=value={fruit};disruptive=1",
            ])
        else:
            expected.extend([
                "method=POST;phase=1;intervention=0;status=200;url=;fruit=;messages=1",
                "id=288632;msg=after-;data=;disruptive=0",
            ])
    results.append({"case": name, "returncode": run.returncode,
                    "stdout": run.stdout, "stderr": run.stderr})
    assert run.returncode == 0, results[-1]
    assert run.stdout.splitlines() == expected, results[-1]
with tempfile.TemporaryDirectory() as tmp:
    invalid = Path(tmp) / "invalid.conf"
    invalid.write_text('SecRule REQUEST_METHOD "@streq GET" "id:288631,phase:1,pass,msg:\'\'"\n')
    for args, code, output in [
        ([], 2, ""),
        ([str(Path(tmp) / "missing.conf")], 3, ""),
        ([str(invalid)], 1, "load=rejected\n"),
    ]:
        run = subprocess.run([binary, *args], capture_output=True, text=True, check=False)
        results.append({"control": args, "returncode": run.returncode,
                        "stdout": run.stdout, "stderr": run.stderr})
        assert run.returncode == code and run.stdout == output, results[-1]
print(json.dumps(results, indent=2))
print("PASS: five known answers, fifteen transactions, three fault controls")
