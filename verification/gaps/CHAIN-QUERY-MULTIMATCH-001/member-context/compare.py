#!/usr/bin/env python3
"""Compare exact public observations, distinguishing chain logs and TX readback."""
import pathlib
import sys


def blocks(text):
    result = {}
    for block in text.split("case|")[1:]:
        name, content = block.split("\n", 1)
        if name in result:
            raise ValueError(f"duplicate case {name}")
        result[name] = content
    if not result:
        raise ValueError("no executed cases")
    return result


def channels(text):
    tx = []
    logs = []
    phases = []
    for line in text.splitlines():
        if line.startswith(("delivery|274802|", "retained|274802|")):
            tx.append(line)
        elif line.startswith(("delivery|", "retained|")):
            logs.append(line)
        else:
            phases.append(line)
    if sum(line.startswith("transaction|") for line in phases) != 8:
        raise ValueError("missing transactions")
    if sum(line == "phases|1|1|1|1|1|0" for line in phases) != 8:
        raise ValueError("missing/failed phases")
    return logs, tx, phases


def compare(native, rust):
    n, r = blocks(native), blocks(rust)
    if n.keys() != r.keys():
        raise ValueError("different executed case inventories")
    return {
        name: tuple(a == b for a, b in zip(channels(n[name]), channels(r[name])))
        for name in n
    }


def self_test():
    base = "case|control\n" + (
        "transaction|/garden\ndelivery|274801|flower|data\n"
        "retained|274802|readback|n=2\nphases|1|1|1|1|1|0\n"
    ) * 8
    assert compare(base, base) == {"control": (True, True, True)}
    assert compare(base, base.replace("flower", "leaf")) == {
        "control": (False, True, True)
    }
    assert compare(base, base.replace("n=2", "n=3")) == {
        "control": (True, False, True)
    }
    for broken in ["", base.replace("phases|1|1|1|1|1|0", "phases|0", 1)]:
        try:
            compare(base, broken)
        except ValueError:
            pass
        else:
            raise AssertionError("incomplete observations must not pass")


if __name__ == "__main__":
    self_test()
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        print("known-answer equality/log-only/TX-only/missing/phase controls passed")
        sys.exit(0)
    result = compare(
        pathlib.Path(sys.argv[1]).read_text(), pathlib.Path(sys.argv[2]).read_text()
    )
    for index, label in enumerate(["chain-log", "TX-readback", "transaction/phase"]):
        passed = sum(row[index] for row in result.values())
        print(f"{label}: {passed}/{len(result)} configurations agree")
    failed = [name for name, row in result.items() if not all(row)]
    for name in failed:
        print("difference:", name, result[name])
    sys.exit(bool(failed))
