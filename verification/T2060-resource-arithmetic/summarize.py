from pathlib import Path
import re

def records(case, impl, rule=206030, kind="record"):
    result = {}
    tx = None
    for line in Path(f"raw/{case}.{impl}.txt").read_text().splitlines():
        if line.startswith("tx="):
            tx = int(line.split()[0][3:])
        if line.startswith(f"{kind} id={rule} "):
            result[tx] = line.split("data=",1)[1]
    return result

def values(case, impl):
    return [v.split(";")[0][6:] for v in records(case, impl).values()]

def after_records(case, impl, rule=206030):
    result = {}
    tx = None
    for line in Path(f"raw/{case}.{impl}.txt").read_text().splitlines():
        if line.startswith("tx="):
            tx = int(line.split()[0][3:])
        if impl == "rust-after" and line.startswith(f"record id={rule} "):
            result[tx] = line.split("data=",1)[1]
        elif impl == "native" and f'[id "{rule}"]' in line:
            m = re.search(r'\[data "([^"]*)"\]', line)
            if m:
                result[len(result)] = m.group(1)
    return result

# Candidate AFTER checks: exact observed public facts compared with native at
# corresponding transaction positions, including empty and missing TX controls.
for case in ("simple", "decimal_prefix", "expanded_plain_plus", "tx_operand", "absent", "empty", "nonnumeric"):
    rust = after_records(case, "rust-after")
    native = after_records(case, "native")
    assert rust == native, f"AFTER returned-fact mismatch in {case}: {rust} != {native}"
assert [after_records("tx_operand", "rust-after")[i] for i in (2,4)] == ["value=7;missing=", "value=5;missing="]
assert after_records("absent", "rust-after")[2] == "value=2;missing="
assert after_records("empty", "rust-after")[2] == "value=2;missing="
assert after_records("nonnumeric", "rust-after")[2] == "value=2;missing="

print("AFTER returned-fact/control assertions passed for the listed cases; this is author-run paired evidence, not independent validation.")
print("tx order: POST GET PUT GET PATCH GET HEAD GET POST GET; HEAD uses isolated pear, others rebind shared apple")
print("Case\timplementation\tload\tlater phase1 retained values (tx:value)")
for case in sorted(p.stem for p in Path("cases").glob("*.conf")):
    for impl in ("native","rust"):
        source = Path(f"raw/{case}.{impl}.txt").read_text()
        load = next(x for x in source.splitlines() if x.startswith("load="))
        vals = "; ".join(f"{k}:{v}" for k,v in records(case,impl).items())
        print(f"{case}\t{impl}\t{load}\t{vals}")
print("Full stage results, numeric/string read messages, later assignments, phase2 and frozen retained messages are in raw/.")
