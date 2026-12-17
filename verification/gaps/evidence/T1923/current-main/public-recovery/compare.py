#!/usr/bin/env python3
"""Compare verbatim public #923 MSG/TX records by transaction and phase."""
import sys
from collections import Counter
from pathlib import Path


def records(path):
    grouped = {}
    for line in Path(path).read_text().splitlines():
        if not line.startswith(("MSG|", "TX|")):
            continue
        fields = line.split("|")
        grouped.setdefault((fields[1], fields[2]), []).append(line)
    return grouped


if len(sys.argv) != 3:
    raise SystemExit("usage: compare.py PARENT_RESULTS CANDIDATE_RESULTS")
for config in ("labels", "counts"):
    print(config)
    for revision, root in (("parent", Path(sys.argv[1])), ("candidate", Path(sys.argv[2]))):
        native = records(root / f"native-{config}.out")
        rust = records(root / f"rust-{config}.out")
        if native.keys() != rust.keys():
            raise SystemExit(f"{revision}/{config}: snapshot sets differ")
        mismatches = [key for key in native if native[key] != rust[key]]
        print(f"  {revision}: {len(native)-len(mismatches)}/{len(native)} exact MSG+TX snapshots; {len(mismatches)} differ")
        if mismatches:
            print("  differing cases:", Counter(case for case, _ in mismatches))
