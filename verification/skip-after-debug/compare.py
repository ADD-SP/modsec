"""Bounded entry/outcome projection; never treat omitted records as matches."""
import pathlib
import re

base = pathlib.Path(__file__).parent / "evidence"
def native_events():
    events, tx, active = [], 0, None
    for line in (base / "native.debug.raw").read_text().splitlines():
        if "Initializing transaction" in line:
            tx += 1
        match = re.search(r'\(Rule: (\d+)\) Executing operator "StrEq"', line)
        if match:
            assert active is None
            active = int(match[1])
            events.append((tx, "entry", active))
        match = re.search(r"Rule returned ([01])\.", line)
        if match:
            assert active is not None
            events.append((tx, "outcome", active, match[1] == "1"))
            active = None
    assert tx == 4 and active is None
    return events

def rust_events(name):
    events = []
    for line in (base / name).read_text().splitlines():
        match = re.search(r'debug tx=(\d+) level=4 operator_execution_started:phase:1:rule:(\d+):', line)
        if match:
            events.append((int(match[1]), "entry", int(match[2])))
        match = re.search(r'debug tx=(\d+) level=4 rule_evaluated:phase:1:rule:(\d+):matched:(true|false)', line)
        if match:
            events.append((int(match[1]), "outcome", int(match[2]), match[3] == "true"))
    return events

def retained(name):
    return re.findall(r'retained rule=(\d+) msg=(?:Some\()?"([^"]*)"', (base / name).read_text())

native = native_events()
before = rust_events("rust.before.raw")
after = rust_events("rust.after.raw")
assert len(native) == 44
assert before != native
assert [e for e in native if e[2] not in (267902, 267903)] == before
assert after == native, (after, native)
assert retained("native.raw") == retained("rust.before.raw") == retained("rust.after.raw")
assert len(retained("native.raw")) == 11
assert (base / "native.raw").read_text().count("result=1") == 4
for name in ("rust.before.raw", "rust.after.raw"):
    assert (base / name).read_text().count("result=Continue") == 4
assert re.findall(r'tx:\w+=.*', (base / "rust.before.raw").read_text()) == re.findall(r'tx:\w+=.*', (base / "rust.after.raw").read_text())
print("PASS: 44 ordered records, 4 distinct transactions, 11 retained messages; before omitted only skipAfter-bearing rules; phase results and Rust TX state unchanged")
