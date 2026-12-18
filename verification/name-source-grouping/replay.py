#!/usr/bin/env python3
"""Replay preserved offline cases using the supplied public native API client."""
import pathlib
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parent
for row in (root / "cases.tsv").read_text().splitlines():
    name, config, uri, body = row.split("\t")
    print("CASE\t" + name, flush=True)
    subprocess.run([sys.argv[1], str(root / (config + ".conf")), uri, body], check=True)
