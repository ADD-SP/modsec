"""Finite private-tree paired probe; no official inputs or external traffic."""
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

output = pathlib.Path(sys.argv[1]).resolve()
output.mkdir(parents=True, exist_ok=True)
executables = sys.argv[2:4]
base = pathlib.Path(tempfile.mkdtemp(prefix="modsec-writers-"))
cases = [
    ("serial-native", "Serial", "Native", "AZ", "On", ""),
    ("serial-headers", "Serial", "Native", "ABZ", "On", ""),
    ("serial-json", "Serial", "JSON", "AZ", "On", ""),
    ("serial-json-bodies", "Serial", "JSON", "ACEZ", "On", ""),
    ("concurrent-json", "Concurrent", "JSON", "AZ", "On", ""),
    ("concurrent-json-bodies", "Concurrent", "JSON", "ACEZ", "On", ""),
    ("serial-secondary-ignored", "Serial", "Native", "AZ", "On", "secondary"),
    ("serial-missing-parent", "Serial", "Native", "AZ", "On", "missing"),
    ("serial-directory", "Serial", "JSON", "AZ", "On", "directory"),
    ("serial-off", "Serial", "Native", "AZ", "Off", ""),
    ("serial-relevant", "Serial", "JSON", "AZ", "RelevantOnly", ""),
]
env = dict(os.environ, TZ=":UTC", LC_ALL="C")
try:
    for name, kind, fmt, parts, engine, variant in cases:
        root = base / name
        config = (f"SecRuleEngine On\nSecAuditEngine {engine}\nSecAuditLogType {kind}\n"
                  f"SecAuditLogFormat {fmt}\nSecAuditLogParts {parts}\n"
                  "SecRequestBodyAccess On\nSecResponseBodyAccess On\n"
                  "SecResponseBodyMimeType text/plain\n"
                  f"SecAuditLog {root / ('missing/audit.log' if variant == 'missing' else 'audit.log')}\n"
                  f"SecAuditLogStorageDir {root / 'records'}\n")
        if variant == "secondary":
            config += f"SecAuditLog2 {root / 'missing/secondary.log'}\n"
        conf = output / f"{name}.conf"
        conf.write_text(config)
        for side, executable in zip(("native", "rust"), executables):
            root.mkdir(mode=0o700)
            if variant == "directory":
                (root / "audit.log").mkdir()
            receipts = []
            # Reopen the same retained files with a fresh ruleset and two more transactions.
            for _ in range(2):
                result = subprocess.run([executable, str(conf), str(root)], env=env, capture_output=True, text=True)
                receipts.append({"exit": result.returncode, "stdout": result.stdout, "stderr": result.stderr})
                if result.returncode:
                    raise RuntimeError((name, side, receipts))
            (output / f"{name}-{side}.json").write_text(json.dumps(receipts, indent=2))
            shutil.copytree(root, output / f"{name}-{side}-tree")
            modes = {str(p.relative_to(root)): oct(p.stat().st_mode & 0o777)
                     for p in root.rglob("*")}
            (output / f"{name}-{side}-modes.json").write_text(json.dumps(modes, indent=2))
            shutil.rmtree(root)
finally:
    shutil.rmtree(base)
