from collections import Counter
import csv
from pathlib import Path

root = Path(__file__).parent
native = root.parent / "native"
cases = list(csv.DictReader((native / "cases.tsv").open(), delimiter="\t"))
inputs = {row.split("\t", 1)[0]: row.split("\t") for row in (native / "inputs.tsv").read_text().splitlines()}
transactions = {}
label = phase = None
for line in (root / "native-matrix.stdout").read_text().splitlines():
    f = line.split("\t")
    if f[0] == "LOAD":
        assert f == ["LOAD", "OK"], f
    elif f[0] == "INPUT":
        label = f[1]
        assert label not in transactions, label
        transactions[label] = {"snapshots": {}, "returns": []}
    elif f[0] == "RETURN":
        transactions[label]["returns"].append(f)
        assert f[2] == "Continue", f
    elif f[0] == "SNAPSHOT":
        phase = f[1]
        assert phase not in transactions[label]["snapshots"], (label, phase)
        transactions[label]["snapshots"][phase] = {"messages": Counter(), "labels": {}, "tx": {}}
    elif f[0] == "MESSAGE":
        snap = transactions[label]["snapshots"][phase]
        snap["messages"][f[1]] += 1
        snap["labels"].setdefault(f[1], []).append((f[2], f[3]))
    elif f[0] == "TX":
        transactions[label]["snapshots"][phase]["tx"][f[1]] = f[2]

assert set(transactions) == {"zero", "single", "duplicate", "fresh-zero"}
for label, transaction in transactions.items():
    row = inputs[label]
    count = {"zero": 0, "single": 1, "duplicate": 2, "fresh-zero": 0}[label]
    assert len(transaction["returns"]) == 6, (label, transaction["returns"])
    assert set(transaction["snapshots"]) == {"request-headers", "request-body", "logging"}
    for phase, snap in transaction["snapshots"].items():
        for case in cases:
            rid, key = case["rule_id"], case["key"]
            input_count = 0 if case["target"] == "ARGS_POST" and case["phase"] == "1" else count
            pending = case["target"] == "ARGS_POST" and case["phase"] == "2" and phase == "request-headers"
            if pending:
                expected = 0
                assert snap["tx"].get(key) == "<absent>", (label, phase, key, snap["tx"].get(key))
            else:
                same = input_count == int(case["count"])
                mode = case["mode"]
                expected = 0 if not same or mode in {"miss", "off-original", "off-intermediate"} else (3 if mode == "repeat" else 1)
                assert snap["tx"].get(key) == str(expected), (label, phase, key, expected, snap["tx"].get(key))
            assert snap["messages"][rid] == expected, (label, phase, rid, expected, snap["messages"][rid])
            downstream = str(int(rid) + 1)
            downstream_expected = 0 if pending else 1
            assert snap["messages"][downstream] == downstream_expected, (label, phase, downstream, downstream_expected, snap["messages"][downstream])
            if expected:
                assert ("apple", "pear") in snap["labels"].get(rid, []), (label, phase, rid, snap["labels"].get(rid))
                assert ("plum", str(expected)) in snap["labels"].get(downstream, []), (label, phase, downstream, snap["labels"].get(downstream))
print(f"PASS Rust physical matrix: {len(cases)} rules x 4 transactions x 3 snapshots; all host stages Continue; primary/downstream labels, counters, round effects, zero/single/duplicate/fresh counts agree with native case expectations")
