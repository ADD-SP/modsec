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

assert values("simple","native") == ["5","5","7","7","6","6","","6","5","5"]
assert values("simple","rust") == ["5","5","+2","+2","-1","-1","","-1","5","5"]
assert values("decimal_prefix","native") == ["5pears","5pears","7","7","6","6","","6","5pears","5pears"]
assert values("expanded_plain_plus","native") == values("expanded_plain_plus","rust") == ["5","5","+2","+2","+2","+2","","+2","5","5"]
assert values("tx_operand","native") == ["5","5","7","7","5","5","","5","5","5"]
for case in ("absent","nonnumeric","empty"):
    assert records(case,"native")[2] == "value=2;missing="
assert records("later_assignment","native",206021)[2] == "assignment=7"
assert records("later_assignment","native",206302)[2] == "value=9"
assert records("later_assignment","native",206021,"retained")[2] == "assignment=7"
for impl in ("native","rust"):
    assert records("expanded_plain_plus",impl,206110)[2] == "value=+2"
    assert records("expanded_plain_plus",impl,206203)[2] == "value=+2"
assert records("simple","native",206108)[2] == "value=7"
assert records("simple","native",206208)[2] == "value=7"
assert "load=-1" in Path("raw/empty_operand.native.txt").read_text()
assert "load=success" in Path("raw/empty_operand.rust.txt").read_text()
assert 'Err(State(MissingVariable("missing")))' in Path("raw/empty.rust.txt").read_text()
print("Control assertions passed; these characterize BEFORE, not compatibility or independent validation.")
print("tx order: POST GET PUT GET PATCH GET HEAD GET POST GET; HEAD uses isolated pear, others rebind shared apple")
print("Case\timplementation\tload\tlater phase1 retained values (tx:value)")
for case in sorted(p.stem for p in Path("cases").glob("*.conf")):
    for impl in ("native","rust"):
        source = Path(f"raw/{case}.{impl}.txt").read_text()
        load = next(x for x in source.splitlines() if x.startswith("load="))
        vals = "; ".join(f"{k}:{v}" for k,v in records(case,impl).items())
        print(f"{case}\t{impl}\t{load}\t{vals}")
print("Full stage results, numeric/string read messages, later assignments, phase2 and frozen retained messages are in raw/.")
