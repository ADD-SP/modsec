#!/usr/bin/env python3
"""Compare exact public-client MSG/TX observations for parent and candidate."""
import sys
from pathlib import Path


def parse(path):
    snapshots = {}
    current = None
    for line in Path(path).read_text().splitlines():
        row = line.split("\t")
        if row[0] == "SNAP":
            current = {"messages": [], "tx": {}}
            snapshots[f"{row[1]}/{row[2]}"] = current
        elif row[0] == "MSG":
            current["messages"].append((row[1], row[2], row[3], tuple(row[4:])))
        elif row[0] == "TX":
            current["tx"][row[1]] = (row[2], row[3])
    return snapshots


def compare(parent, candidate, label):
    for config in ("labels", "counts", "counts-values"):
        native = parse(parent / f"native-{config}.stdout")
        rust = parse(parent / f"rust-{config}.stdout")
        cand_native = parse(candidate / f"native-{config}.stdout")
        cand_rust = parse(candidate / f"rust-{config}.stdout")
        assert native.keys() == rust.keys() == cand_native.keys() == cand_rust.keys()
        baseline_equal = sum(native[key] == rust[key] for key in native)
        candidate_equal = sum(cand_native[key] == cand_rust[key] for key in cand_native)
        print(f"{label} {config}: parent {baseline_equal}/{len(native)}; candidate {candidate_equal}/{len(cand_native)} exact MSG+TX snapshots")


if len(sys.argv) == 2:
    root = Path(sys.argv[1])
    parent = {"labels": root / "parent-native-labels.stdout"}
    # The combined archive uses parent- prefixes for the parent result set.
    class Prefix:
        def __init__(self, prefix): self.prefix = prefix
        def __truediv__(self, name): return root / (self.prefix + name)
    compare(Prefix("parent-"), root, "integrated-main")
elif len(sys.argv) == 3:
    compare(Path(sys.argv[1]), Path(sys.argv[2]), "paired")
else:
    raise SystemExit("usage: compare.py RAW_DIR | compare.py PARENT_RESULTS CANDIDATE_RESULTS")
