"""Finite author probe: no network; destinations only beneath mkdtemp-owned tree."""
import os
import pathlib
import shutil
import subprocess
import tempfile
import sys

output = pathlib.Path(sys.argv[1]).resolve()
output.mkdir(parents=True, exist_ok=True)
native, rust = sys.argv[2:4]
base = pathlib.Path(tempfile.mkdtemp(prefix="modsec-audit-init-"))
try:
    for case in ("healthy", "missing-primary", "missing-secondary", "directory-primary", "directory-secondary", "missing-storage-parent", "blocked-storage-parent"):
        root = base / case
        for side, executable in (("native", native), ("rust", rust)):
            root.mkdir(mode=0o700)
            primary = "missing/index.log" if case == "missing-primary" else "index.log"
            secondary = "missing/second.log" if case == "missing-secondary" else "second.log"
            storage = "missing/records" if case == "missing-storage-parent" else "blocked/records" if case == "blocked-storage-parent" else "records"
            if case == "directory-primary":
                (root / primary).mkdir()
            if case == "directory-secondary":
                (root / secondary).mkdir()
            if case == "blocked-storage-parent":
                (root / "blocked").write_bytes(b"garden\n")
            config = ("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\n"
                      f"SecAuditLog {root / primary}\nSecAuditLogStorageDir {root / storage}\n")
            if case in ("missing-secondary", "directory-secondary"):
                config += f"SecAuditLog2 {root / secondary}\n"
            config_file = output / f"{case}.conf"
            config_file.write_text(config)
            result = subprocess.run([executable, str(config_file), str(root)], capture_output=True, text=True)
            (output / f"{case}-{side}.txt").write_text(f"EXIT {result.returncode}\n{result.stdout}STDERR\n{result.stderr}")
            shutil.copytree(root, output / f"{case}-{side}-tree")
            shutil.rmtree(root)
finally:
    shutil.rmtree(base)
