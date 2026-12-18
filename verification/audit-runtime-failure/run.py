"""Finite offline author probe; exclusively owned ordinary temporary files only."""
import datetime
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time

out = pathlib.Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
base = pathlib.Path(tempfile.mkdtemp(prefix="modsec-runtime-pair-"))
try:
    for case in ("healthy", "blocked-day", "blocked-minute", "directory-record"):
        root = base / case
        config = ("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\n"
                  f"SecAuditLog {root}/index.log\nSecAuditLogStorageDir {root}/records\n"
                  f"SecDebugLog {root}/debug.log\nSecDebugLogLevel 1\n")
        conf = out / f"{case}.conf"
        conf.write_text(config)
        # Identical fixture names for both engines; no clock overrides or instrumentation.
        start = int(time.time())
        stamps = [datetime.datetime.fromtimestamp(start + delta) for delta in range(-60, 61)]
        for side, exe in (("native", sys.argv[2]), ("rust", sys.argv[3])):
            root.mkdir(mode=0o700)
            storage = root / "records"
            storage.mkdir()
            for stamp in stamps:
                day = storage / stamp.strftime("%Y%m%d")
                minute = day / stamp.strftime("%Y%m%d-%H%M")
                if case == "blocked-day":
                    day.write_bytes(b"garden\n")
                elif case == "blocked-minute":
                    day.mkdir(exist_ok=True)
                    minute.write_bytes(b"garden\n")
                elif case == "directory-record":
                    minute.mkdir(parents=True, exist_ok=True)
                    (minute / (stamp.strftime("%Y%m%d-%H%M%S") + "-apple")).mkdir()
            result = subprocess.run([exe, str(conf), str(root), "single" if case == "healthy" else "repeat"], capture_output=True, text=True, timeout=20)
            if abs(time.time() - start) > 50:
                raise RuntimeError("clock window exhausted; evidence invalid")
            (out / f"{case}-{side}.txt").write_text(f"EXIT {result.returncode}\n{result.stdout}STDERR\n{result.stderr}")
            shutil.copytree(root, out / f"{case}-{side}-tree")
            shutil.rmtree(root)
finally:
    shutil.rmtree(base)
