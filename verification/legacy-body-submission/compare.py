"""Compare only named single-chunk cases and public stage observables; fail closed."""
import json
import re
import shlex
import sys

CASES = {"whole", "empty-only", "boundary-whole", "beyond-whole", "fresh-whole"}
STAGES = {"append-0", "phase2", "phase3", "logging"}


def native(text):
    calls, records, intervention_messages = {}, [], {}
    for line in text.splitlines():
        fields = shlex.split(line)
        if not fields or fields[0] not in {"CALL", "STATE", "LOG"}:
            continue
        row = dict(field.split("=", 1) for field in fields[1:])
        case, stage = row["case"], row["stage"]
        if case not in CASES or stage not in STAGES:
            continue
        key = (case, stage)
        if fields[0] == "CALL":
            if key in calls:
                raise ValueError("duplicate native call")
            calls[key] = int(row["result"])
        elif fields[0] == "STATE":
            # Native exposes disruptive rule messages through intervention.log,
            # not the server callback. Rust messages() retains both channels.
            text = row.get("log", "")
            rule = re.search(r'\[id "(\d+)"\]', text)
            msg = re.search(r'\[msg "([^"]*)"\]', text)
            if rule:
                if not msg:
                    raise ValueError("missing intervention message metadata")
                records.append(dict(case=case, stage=stage, id=int(rule[1]), msg=msg[1]))
                intervention_messages[case] = intervention_messages.get(case, 0) + 1
            row["logs"] = int(row["logs"]) + intervention_messages.get(case, 0)
            records.append(dict(case=case, stage=stage, result=calls[key], **{
                k: int(row[k]) for k in ("body_length", "logs", "intervention", "status")
            }))
        else:
            rule = re.search(r'\[id "(\d+)"\]', row["text"])
            msg = re.search(r'\[msg "([^"]*)"\]', row["text"])
            if not rule or not msg:
                raise ValueError("missing rule log metadata")
            records.append(dict(case=case, stage=stage, id=int(rule[1]), msg=msg[1]))
    if set(calls) != {(c, s) for c in CASES for s in STAGES}:
        raise ValueError("incomplete native calls")
    return records


def compare(a, b):
    expected = native(a)
    actual = [json.loads(line) for line in b.splitlines()]
    if actual != expected:
        raise ValueError(f"observable difference\nNATIVE {expected}\nRUST {actual}")
    return len(CASES)


def self_test():
    # Independent known answer, plus missing call, corrupted status and missing output.
    lines, records = [], []
    for case in sorted(CASES):
        for stage in sorted(STAGES):
            lines += [f"CALL case={case} stage={stage} result=1", f"STATE case={case} stage={stage} body_length=0 logs=0 intervention=1 status=403"]
            records.append(dict(case=case, stage=stage, result=1, body_length=0, logs=0, intervention=1, status=403))
    source = "\n".join(lines)
    rust = "\n".join(json.dumps(row) for row in records)
    assert compare(source, rust) == 5
    for left, right in [(source, rust.replace('403', '200', 1)), ("\n".join(lines[2:]), rust), (source, "")]:
        try:
            compare(left, right)
        except ValueError:
            pass
        else:
            raise AssertionError("fault was accepted")
    # Disruptive messages are returned in intervention.log instead of callback.
    denial = '[id "91"] [msg "fruit denied"]'
    lines[1] += " log=" + json.dumps(denial)
    for row in records:
        if row["case"] == sorted(CASES)[0]:
            row["logs"] += 1
    records.insert(0, dict(case=sorted(CASES)[0], stage=sorted(STAGES)[0], id=91, msg="fruit denied"))
    assert compare("\n".join(lines), "\n".join(json.dumps(row) for row in records)) == 5
    print("2 known answers (callback/state and intervention message) and 3 fault controls passed")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    else:
        print(f"{compare(open(sys.argv[1]).read(), open(sys.argv[2]).read())} actual pairs passed")
