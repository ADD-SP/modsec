"""Compare only observed ordinary rule results; do not infer omitted debug events."""
import ast
import re
import sys
from pathlib import Path

native = []
level = None
rule = None
for line in Path(sys.argv[1]).read_text().splitlines():
    if line.startswith("LEVEL "):
        level = int(line.split()[1])
        assert line.endswith("LOAD 2")
    elif line.startswith("TX "):
        _, tx, method = line.split()
        native.append([level, method, []])
        rule = None
    elif "Executing operator" in line:
        rule = int(re.search(r"\(Rule: (\d+)\)", line)[1])
    elif "Rule returned " in line:
        fields = line.split("|", 3)
        assert fields[0] == "4" and fields[1] == tx
        matched = fields[3] == "Rule returned 1."
        phase = 1 if rule == 262201 else 2
        native[-1][2].append((4, f"rule_evaluated:phase:{phase}:rule:{rule}:matched:{str(matched).lower()}"))
    elif line.startswith(("HEADERS ", "BODY ", "LOGGING ")):
        assert line.endswith(" 1")
rust = []
for line in Path(sys.argv[2]).read_text().splitlines():
    match = re.fullmatch(r"level=(None|Some\((\d+)\)) method=(GET|POST) results=(.*)", line)
    if match:
        rust.append([-1 if match[1] == "None" else int(match[2]), match[3], ast.literal_eval(match[4])])
assert len(native) == len(rust) == 12, (len(native), len(rust))
assert native == rust
print("12 labelled transactions agree: default/0/4/9, GET/POST/GET, ordered rule results")
