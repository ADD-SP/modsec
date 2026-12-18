#!/usr/bin/env python3
"""Bounded ad-hoc public-API replay, not an all-channel equivalence tool."""
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent

def execute(binary, config, label):
    result = subprocess.run([binary, str(config), label], capture_output=True, text=True, check=False)
    return {"returncode": result.returncode, "stdout": result.stdout, "stderr": result.stderr}

def projection(raw, side):
    if raw["returncode"] != 0 or raw["stderr"]:
        raise ValueError("process failure")
    lines = raw["stdout"].splitlines()
    load = next((line[5:] for line in lines if line.startswith("load=")), None)
    if load is None:
        raise ValueError("missing load")
    accepted = load == "ok" if side == "rust" else int(load) >= 0
    if not accepted:
        return {"accepted": False}
    required = ["headers=Ok(Continue)", "body=Ok(Continue)"] if side == "rust" else ["headers=1", "body=1", "intervention=0:0"]
    if not all(line in lines for line in required):
        raise ValueError("incomplete or non-continuing execution")
    return {"accepted": True, "messages": [line[8:] for line in lines if line.startswith("message=")]}

def controls():
    good = {"returncode": 0, "stderr": "", "stdout": "load=ok\nheaders=Ok(Continue)\nbody=Ok(Continue)\nmessage=fruit\n"}
    assert projection(good, "rust") == {"accepted": True, "messages": ["fruit"]}
    assert projection({**good, "stdout": "load=error:syntax\n"}, "rust") == {"accepted": False}
    for raw in [
        {**good, "returncode": 2}, {**good, "stderr": "fault"},
        {**good, "stdout": "body=Ok(Continue)\n"},
        {**good, "stdout": good["stdout"].replace("body=Ok(Continue)\n", "")},
        {**good, "stdout": good["stdout"].replace("headers=Ok(Continue)", "headers=Err(State(InvalidName))")},
        {**good, "stdout": good["stdout"].replace("headers=Ok(Continue)", "headers=Ok(Deny)")},
    ]:
        try:
            projection(raw, "rust")
        except ValueError:
            pass
        else:
            raise AssertionError("fault accepted")
    assert projection(good, "rust")["messages"] != ["wrong"]
    native = {"returncode": 0, "stderr": "", "stdout": "load=1\nheaders=1\nbody=1\nintervention=0:0\nmessage=fruit\n"}
    assert projection(native, "native") == {"accepted": True, "messages": ["fruit"]}
    assert projection({**native, "stdout": "load=-1\n"}, "native") == {"accepted": False}
    try:
        projection({**native, "stdout": native["stdout"].replace("body=1\n", "")}, "native")
    except ValueError:
        pass
    else:
        raise AssertionError("native incomplete execution accepted")
    print("controls=12 passed")

def main():
    controls()
    if len(sys.argv) != 3:
        raise SystemExit("usage: reproduce.py NATIVE_BINARY RUST_BINARY")
    fixtures = ROOT / "fixtures"
    fixtures.mkdir(exist_ok=True)
    update = ('SecRuleEngine On\n'
        'SecAction "id:81201,phase:1,pass,nolog,setvar:TX.pre%{REQUEST_HEADERS:X-Label}%=2"\n'
        'SecAction "id:81202,phase:1,pass,nolog,setvar:TX.pre%{REQUEST_HEADERS:X-Label}=+3"\n'
        'SecRule TX "@streq 5" "id:81203,phase:2,pass,log,logdata:\'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}\'"\n')
    cases = []
    for i, label in enumerate(["fruit=peach", "fruit.branch:ripe/+", "fruit%{TX.absent}", "-fruit-", "fruit label", "fruit,tag", "fruit'quote"]):
        cases.append((f"punctuation-{i}", update, label, [f"TX:pre{label}|5"]))
    for suffix, name in [("%", "prefixed"), ("%tail", "prefixedtail"), ("%{TX.absent}", "prefixed")]:
        source = ('SecRuleEngine On\nSecAction "id:81501,phase:1,pass,nolog,setvar:TX.pre%{REQUEST_HEADERS:X-Label}' + suffix + '"\n'
                  'SecRule TX "@streq 1" "id:81502,phase:2,pass,log,logdata:\'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}\'"\n')
        cases.append(("template-"+str(len(cases)), source, "fixed", ["TX:"+name+"|1"]))
    source = ('SecRuleEngine On\n'
        'SecAction "id:81301,phase:1,pass,nolog,setvar:TX.%{REQUEST_HEADERS:X-Label}=plum"\n'
        'SecAction "id:81302,phase:1,pass,nolog,setvar:TX.copy=%{TX.fruit=peach}"\n'
        'SecRule TX:fruit=peach "@streq plum" "id:81303,phase:1,pass,log,logdata:direct"\n'
        'SecRule &TX:fruit=peach "@eq 1" "id:81304,phase:1,pass,log,logdata:count"\n'
        'SecRule TX:copy "@streq plum" "id:81305,phase:1,pass,log,logdata:copy"\n')
    cases.append(("literal-readback", source, "fruit=peach", ["direct", "count", "copy"]))
    cases.append(("edge-hyphen-readback", source.replace("fruit=peach", "-fruit-label-"), "-fruit-label-", ["direct", "count", "copy"]))
    source = ('SecRuleEngine On\nSecAction "id:81401,phase:1,pass,nolog,setvar:TX.%{TX.absent}=plum,setvar:TX.marker=yes"\n'
        'SecRule TX:marker "@streq yes" "id:81402,phase:1,pass,log,logdata:continued"\n')
    cases.append(("missing-empty", source, "", ["continued"]))
    original = (ROOT / "original.rules").read_text()
    cases.append(("original-exact", original, "PHPSESSID=rAAAAAAA2t5uvjq435r4q7ib3vtdjq120", [""]))
    cases.append(("original-readback", original + '\nSecRule TX "@streq 1" "id:81103,phase:2,pass,log,logdata:\'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}\'"\n', "PHPSESSID=rAAAAAAA2t5uvjq435r4q7ib3vtdjq120", ["", "TX:somethingPHPSESSID=rAAAAAAA2t5uvjq435r4q7ib3vtdjq120|1"]))
    cases.append(("rejected-extra-equals", 'SecAction "id:81403,phase:1,setvar:TX.fruit=plum=pear"\n', "", None))
    records = []
    for name, source, label, expected in cases:
        path = fixtures / (name + ".conf")
        path.write_text(source)
        record = {"id": name, "header": label, "config": str(path.relative_to(ROOT)), "expected": {"accepted": False} if expected is None else {"accepted": True, "messages": expected}}
        for side, binary in zip(["native", "rust"], sys.argv[1:]):
            record[side] = execute(binary, path, label)
            try:
                record[side]["projection"] = projection(record[side], side)
            except (ValueError, StopIteration) as error:
                record[side]["fault"] = str(error)
        record["passed"] = all(record[side].get("projection") == record["expected"] for side in ["native", "rust"])
        records.append(record)
    out = ROOT / "evidence" / "pairs.json"
    out.write_text(json.dumps(records, indent=2) + "\n")
    print(f"pairs={len(records)} passed={sum(r['passed'] for r in records)}")
    if not all(r["passed"] for r in records):
        for record in records:
            if not record["passed"]: print(json.dumps(record, indent=2))
        raise SystemExit(1)

if __name__ == "__main__":
    main()
