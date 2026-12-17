#!/usr/bin/env python3
"""Offline synthetic public-API chronology; fixed private diagnostic path only."""
from pathlib import Path
import hashlib
import os
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
OUT = HERE / "evidence"
OUT.mkdir(exist_ok=True)

def run(args, **kwargs):
    return subprocess.run(args, check=True, text=True, **kwargs)

flags = subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"], text=True).split()
with tempfile.TemporaryDirectory(prefix="modsec-chronology-") as tmp:
    for reduced in (False, True):
        suffix = "-reduced" if reduced else ""
        binary = str(Path(tmp) / "native")
        run(["g++", "-std=c++17", "-Wall", "-Wextra", "-Werror", *(["-DREDUCED"] if reduced else []), str(HERE / "native.cpp"), *flags, "-o", binary])
        diagnostic = Path(tmp) / "garden.debug"
        diagnostic.unlink(missing_ok=True)
        with (OUT / f"native{suffix}.raw").open("w") as output:
            run([binary], cwd=tmp, env={**os.environ, "LD_LIBRARY_PATH": "/usr/local/lib"}, stdout=output)
        with (OUT / f"rust{suffix}.raw").open("w") as output:
            run(["cargo", "run", "-p", "modsec", "--locked", "--example", "diagnostic_chronology", *(["--", "--reduced"] if reduced else [])], cwd=ROOT, stdout=output)
with (OUT / "versions.txt").open("w") as output:
    for cmd in (["pkg-config", "--modversion", "modsecurity"], ["rustc", "--version"], ["cargo", "--version"]):
        run(cmd, stdout=output)
    output.write("native release archive sha256=" + hashlib.sha256(Path("/opt/modsecurity-v3.0.17.tar.gz").read_bytes()).hexdigest() + "\n")
