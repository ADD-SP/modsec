"""Compare retained ordinary garden observations, not engine prose."""
from pathlib import Path
root = Path(__file__).parent

def cases(name):
    result = {}
    current = None
    for line in (root / name).read_text().splitlines():
        if line.startswith("CASE "):
            current = line[5:]
            result[current] = []
        elif current:
            result[current].append(line)
    return result

native, before, after = [cases(n) for n in ("native.out", "before.out", "after.out")]
assert native.keys() == before.keys() == after.keys()
changed = 0
for label, n in native.items():
    b, a = before[label], after[label]
    logs = lambda lines: [s for s in lines if " data=" in s]
    assert logs(n) == logs(a), (label, logs(n), logs(a))
    assert "intervention=0" in n and "phase-return=1" in n and "uri-return=1" in n
    assert "outcome=Continue" in a and "outcome=Continue" in b
    # TX counts and references are unaffected, including repeated occurrences.
    assert [s.split(" reference=")[-1] for s in logs(b)] == [s.split(" reference=")[-1] for s in logs(a)]
    assert [s for s in logs(b) if s.startswith("readback")] == [s for s in logs(a) if s.startswith("readback")]
    changed += logs(b) != logs(a)
assert changed == 9, changed
print(f"{len(native)} paired cases align; {changed} baseline spelling discrepancies repaired; references/count controls unchanged")
