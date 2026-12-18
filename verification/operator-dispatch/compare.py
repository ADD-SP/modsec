"""Compare only the declared ordinary operator-entry/outcome/retained projection."""
import pathlib
import re

base = pathlib.Path(__file__).parent / "evidence"
native = (base / "native.debug.raw").read_text()
rust = (base / "rust.after.raw").read_text()
# Compare ordered rule entry and predicate outcomes. Exclude unconditional actions;
# do not merge transactions: each native initialization is a new numbered group.
native_events = []
tx = 0
active = None
for line in native.splitlines():
    if "Initializing transaction" in line:
        tx += 1
    match = re.search(r'\(Rule: (\d+)\) Executing operator "StrEq" with param "([^"]*)" against (.*?)\.', line)
    if match:
        active = int(match[1])
        target = match[3]
        family, selection = ("TX", "literal") if target.startswith("TX:") else (target, "whole" if target == "TX" else "scalar")
        native_events.append((tx, "entry", active, family, selection, len(match[2])))
    match = re.search(r"Rule returned ([01])\.", line)
    if match:
        assert active is not None
        native_events.append((tx, "outcome", active, match[1] == "1"))
        active = None
rust_events = []
for line in rust.splitlines():
    match = re.search(r"debug tx=(\d+) level=4 operator_execution_started:phase:1:rule:(\d+):operator:string:Streq:target:([^:]+):selection:([^:]+):operand:literal:configured_bytes:(\d+):negated:false", line)
    if match:
        rust_events.append((int(match[1]), "entry", int(match[2]), match[3], match[4], int(match[5])))
    match = re.search(r"debug tx=(\d+) level=4 rule_evaluated:phase:1:rule:(\d+):matched:(true|false)", line)
    if match:
        rust_events.append((int(match[1]), "outcome", int(match[2]), match[3] == "true"))
assert native_events and native_events == rust_events, (native_events, rust_events)
# Public retained records also preserve transaction order (including repeated GET).
def retained(text):
    return re.findall(r'retained rule=(\d+) msg=(?:Some\()?"([^"]*)"', text)
assert len(retained(rust)) == 8
assert retained((base / "native.raw").read_text()) == retained(rust)
assert (base / "native.raw").read_text().count("result=1") == 3
assert rust.count("result=Continue") == 3
before = (base / "rust.before.raw").read_text()
assert "operator_execution_started:" not in before
assert retained(before) == retained(rust)
print(f"PASS: {len(native_events)} ordered entries/outcomes across 3 transactions; retained messages and phase outcomes unchanged")
