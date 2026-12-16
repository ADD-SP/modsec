#!/usr/bin/env python3
"""Check author-side named-count prior/corrected Rust against native outputs."""

from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent
RAW = ROOT / "raw"


def transactions(path: Path, native: bool = False):
    lines = path.read_text().splitlines()
    loads = [line for line in lines if line.startswith("load=")]
    assert len(loads) == 1, (path, loads)
    if native:
        assert re.fullmatch(r"load=[1-9][0-9]* error=\"\"", loads[0]), (path, loads)
    else:
        assert loads == ["load=ok"], (path, loads)
    result = {}
    current = None
    for line in lines:
        if line.startswith("transaction="):
            current = int(line.split()[0].split("=", 1)[1])
            result[current] = {"messages": [], "status": None}
        elif current is not None and line.startswith("processRequestHeaders="):
            result[current]["status"] = line.split("=", 1)[1]
        elif current is not None and line.startswith("message order="):
            match = re.fullmatch(r'message order=(\d+) id=(\d+) msg="(.*?)" data="(.*?)"', line)
            assert match, line
            _, rule_id, message, data = match.groups()
            result[current]["messages"].append((int(rule_id), message, data))
    assert len(result) == 3, (path, result)
    if native:
        assert all(item["status"] == "1" for item in result.values()), path
    return result


names = sorted(path.stem for path in (ROOT / "fixtures").glob("*.conf"))
assert len(names) == 7, names
for name in names:
    native = transactions(RAW / f"native-{name}.stdout", native=True)
    corrected = transactions(RAW / f"current-{name}.stdout")
    prior = transactions(RAW / f"prior-{name}.stdout")
    for tx in range(1, 4):
        assert corrected[tx]["status"] == "Ok(Continue)", (name, tx, corrected[tx])
        assert corrected[tx]["messages"] == native[tx]["messages"], (name, tx)
        assert prior[tx]["status"] is not None, (name, tx)

    for rust_revision in ("prior", "current"):
        output = (RAW / f"{rust_revision}-{name}.stdout").read_text()
        assert 'key="" error=InvalidName("")' in output
        assert 'key="TX." error=InvalidName("")' in output

# The ordinary empty SecAction exposes the actual continuation regression.
prior_results = transactions(RAW / "prior-action-empty.stdout")
assert prior_results[1]["status"] == 'Err(State(InvalidName("")))'
assert [m[0] for m in prior_results[1]["messages"]] == [9101]
fixed_results = transactions(RAW / "current-action-empty.stdout")
assert [m[0] for m in fixed_results[1]["messages"]] == [9101, 9103, 9104, 9121, 9122]

# The one normal conditional rule misses GET and hits POST; only a hit evaluates
# the empty assignment. On a miss prior and corrected behavior both continue.
prior_conditional = transactions(RAW / "prior-conditional-empty.stdout")
fixed_conditional = transactions(RAW / "current-conditional-empty.stdout")
assert prior_conditional[1] == fixed_conditional[1]
assert prior_conditional[2]["status"] == 'Err(State(InvalidName("")))'
assert [m[0] for m in prior_conditional[2]["messages"]] == [9101]

# Named nonempty and no-assignment controls retain continuation on both Rust revisions.
for name in ("action-named", "action-no-assignment", "conditional-named"):
    for tx in range(1, 4):
        assert transactions(RAW / f"prior-{name}.stdout")[tx] == transactions(
            RAW / f"current-{name}.stdout"
        )[tx]

print(f"PASS: 7 same-file configs x 3 transactions; corrected Rust/native messages match; prior empty-assignment failures and controls asserted")
