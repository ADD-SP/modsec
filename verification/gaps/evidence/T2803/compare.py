"""Known-answer projections, not a complete REG assertion adapter."""
import json
from pathlib import Path
root=Path(__file__).parent
parts=((root/"rust.stdout").read_text()+(root/"body.stdout").read_text()).split("file\t")[1:]
rust={Path(p.splitlines()[0]).stem:p.splitlines()[1:] for p in parts}
held={"body-default"}
phase={"request_headers":1,"request_body":2,"response_headers":3,"response_body":4,"logging":5}
def native(lines):
    assert sum(l.startswith("load\t") for l in lines)==1, "missing/duplicate native load"
    accepted=any(l.startswith("load\t") and int(l.split("\t")[1])>=0 for l in lines)
    stages=[int(p[3]) for l in lines if (p:=l.split("\t"))[0]=="stage" and p[1] in phase]
    messages=[]
    for l in lines:
        if not l.startswith("message\t"): continue
        p=l.split("\t")[1].split(":")
        messages.append((int(p[0]),int(p[1]),bytes.fromhex(p[3]).decode(),bytes.fromhex(p[4]).decode()))
    assert len(stages)==(5 if accepted else 0), "incomplete phase observations"
    return accepted,stages,messages
def option(s):
    return "" if s=="None" else json.loads(s[5:-1])
def observed(lines):
    assert sum(l.startswith("load\t") for l in lines)==1, "missing/duplicate Rust load"
    accepted="load\taccept" in lines
    stages=[int(l.split("\t")[2]) for l in lines if l.startswith("stage\t")]
    messages=[]
    for l in lines:
        if not l.startswith("message\t"): continue
        p=l.split("\t")[1].split(":",3)
        messages.append((int(p[0]),int(p[1]),option(p[2]),option(p[3])))
    assert len(stages)==(5 if accepted else 0), "incomplete phase observations"
    return accepted,stages,messages
count=0
for path in sorted(root.glob("*.native")):
    name=path.stem
    n=native(path.read_text().splitlines()); r=observed(rust[name])
    if name in held:
        assert n==(True,[0,0,0,0,0],[]) and r==(True,[0,403,0,0,0],[]), (n,r)
        print("HELD",name,"native",n,"rust",r);continue
    assert r==n,(name,n,r)
    count+=1
    print("MATCH",name,r)
assert count==67, count
# Negative control: a wrong allow phase projection must not compare equal.
control=native((root/"rule-On-Off.native").read_text().splitlines())
assert (control[0],control[1],control[2]+[(1,999,"wrong","")])!=control
assert observed(["load\treject\tSyntax"])!=(True,[],[])
assert control==(True,[0,0,0,0,0],[(1,101,"first",""),(1,201,"p1","")])
assert native((root/"rule-deny-DetectionOnly-On-first.native").read_text().splitlines())==(True,[417,0,0,0,0],[(1,101,"first","")])
for parser, broken in [(native, []), (observed, []), (observed, ["load\taccept"]), (native, ["load\t1\t"])]:
    try:
        parser(broken)
    except AssertionError:
        pass
    else:
        raise AssertionError("fault control accepted missing observations")
print("PASS",count,"measured projections; one separate omitted-body-action default Gap; negative controls passed")
