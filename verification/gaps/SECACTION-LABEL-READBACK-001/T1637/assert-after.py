from pathlib import Path
import json
root = Path(__file__).resolve().parent
rows = json.loads((root / "ordered-observations-after.json").read_text())
assert len(rows) == 134
assert len((root / "raw-final/status.tsv").read_text().splitlines()) == 268
assert all(line.endswith("\t0") for line in (root / "raw-final/status.tsv").read_text().splitlines())
core = 0
for row in rows:
    name = row["fixture"]
    if not name.startswith("new-") or "flip-" in name:
        continue
    _, kind, label, update, logging = name.split("-")
    core += 1
    native = row["native"]
    rust = row["rust_after"]
    assert native["accepted"] and rust["accepted"], name
    assert len(native["transactions"]) == len(rust["transactions"]) == 4, name
    if label == "literal":
        expected = "quince-solid"
    elif label == "fruit":
        expected = "quince"
    elif label == "absent":
        expected = {"none": None, "before": "quince-before", "after": "quince-first", "repeat": "quince-last", "split": "quince-last"}[update]
    elif kind == "rule" and label in {"empty", "absent"} and (label == "empty" or update == "none"):
        expected = ""  # SecRule retains a matched empty-label event.
    else:
        expected = None  # Declared present-empty SecAction template omits primary event.
    if kind == "rule" and label in {"empty", "absent"} and expected is None:
        expected = ""  # SecRule retains a matched empty-label event.
    for index, (n_tx, r_tx) in enumerate(zip(native["transactions"], rust["transactions"])):
        should_log = logging == "log" and (kind == "action" or index == 2)
        wanted = expected if should_log else None
        def primary(tx):
            return next((event.split("|")[1] for event in tx["events"] if event.startswith("91001|")), None)
        assert primary(n_tx) == primary(r_tx) == wanted, (name, index, primary(n_tx), primary(r_tx), wanted)
        if index == 0:
            assert "phase1=Ok(Continue)" in r_tx["header"], (name, r_tx["header"])
        assert n_tx["events"][-1:] == r_tx["events"][-1:] or kind == "action", name
    assert [tx["events"] for tx in native["transactions"][:1]] == [native["transactions"][3]["events"]]
    assert [tx["events"] for tx in rust["transactions"][:1]] == [rust["transactions"][3]["events"]]
assert core == 80, core
residual = [row for row in rows if "flip-" in row["fixture"]]
assert len(residual) == 32
assert all(row["native"]["accepted"] and not row["rust_after"]["accepted"] for row in residual)
print("PASS: 134 shared configs / 268 exits; 80 core direct-event projections match; 32 update log/nolog admission errors remain explicit; ordered fresh transactions recorded.")
