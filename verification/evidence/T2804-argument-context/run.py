#!/usr/bin/env python3
"""Offline shared-fixture public-API probe; does not assert blanket compatibility."""
import json, pathlib, subprocess, sys

def rows(text):
    return [s for s in text.splitlines() if s.startswith(("callback\t", "retained\t"))]

def validate(text, engine):
    expected = "phases\t1\t1" if engine == "native" else "phases\tContinue\tContinue"
    if not text.startswith("accepted\n") or expected not in text.splitlines():
        raise ValueError("load/phase result is not a completed accepted execution")

def self_test():
    known = "accepted\ncallback\tfruit\tpear\t\nphases\t1\t1\nretained\tfruit\tpear\t\n"
    validate(known, "native")
    assert rows(known) == ["callback\tfruit\tpear\t", "retained\tfruit\tpear\t"]
    assert rows(known) != rows(known.replace("pear", "plum"))
    for bad in ("rejected\n", known.replace("phases\t1\t1", "phases\t1\t0")):
        try:
            validate(bad, "native")
        except ValueError:
            pass
        else:
            raise AssertionError("negative load/phase control was accepted")
    failed = subprocess.run([sys.executable, "-c", "raise SystemExit(7)"], check=False)
    assert failed.returncode == 7
    print("known-answer, changed-value, rejected-load, failed-phase and failed-client controls passed")

self_test()
if sys.argv[1:] == ["--self-test"]:
    raise SystemExit(0)
root = pathlib.Path(__file__).resolve().parent
out = root / sys.argv[1]
out.mkdir(exist_ok=True)
inputs = root / "inputs"
inputs.mkdir(exist_ok=True)
cases = [
("query_anchored", '{}', "Apple=&berry=plum&apple=pear", "application/json"),
("form_anchored", 'Apple=&berry=plum&apple=pear', "", "application/x-www-form-urlencoded"),
("three", '{"apple":"pear","berry":"plum","citrus":"lime"}', "", "application/json"),
("array_types", '["pear",7,true,false,null,""]', "", "application/json"),
("nested", '{"apple":{"label":"pear"},"berry":["plum","lime"]}', "", "application/json"),
("trailing_miss", '{"apple":"pear","berry":""}', "", "application/json"),
("query_interleaved", '{}', "apple=pear&berry=plum&apple=lime", "application/json"),
("form_interleaved", 'apple=pear&berry=plum&apple=lime', "", "application/x-www-form-urlencoded"),
("case_group", '{}', "Apple=pear&berry=plum&apple=lime", "application/json"),
("object", '{"apple":"pear","berry":"plum"}', "", "application/json"),
("object_reverse", '{"berry":"plum","apple":"pear"}', "", "application/json"),
("single", '{"apple":"pear"}', "", "application/json"),
("array", '["pear","plum"]', "", "application/json"),
("scalar", '"pear"', "", "application/json"),
("number", "7", "fruit=quince", "application/json"),
("boolean", "true", "fruit=quince", "application/json"),
("null", "null", "fruit=quince", "application/json"),
("empty_key", "=pear&berry=plum", "=quince&berry=plum", "application/x-www-form-urlencoded"),
("empty", '{}', "", "application/json"),
("miss", '{"apple":""}', "", "application/json"),
("query", '{"apple":"pear","berry":"plum"}', "fruit=quince", "application/json"),
("collision", '{"apple":"pear","berry":"plum"}', "json.apple=quince", "application/json"),
("query_only", '{}', "fruit=quince&berry=lime", "application/json"),
("form", "apple=pear&berry=plum", "", "application/x-www-form-urlencoded"),
("text", '{"apple":"pear","berry":"plum"}', "fruit=quince", "text/plain"),
]
variants = []
for family, target in [("get", "ARGS_GET"), ("post", "ARGS_POST")]:
    variants.append((f"{family}_lower", target.lower(), "@rx .+", 2, "", True))
    for phase in [1, 2, 3, 5]:
        variants.append((f"{family}{phase}", target, "@rx .+", phase, "", True))
    for label, op, extra in [("capture", "@rx (.+)", ",capture"),
                              ("upper", "@rx .+", ",t:uppercase"),
                              ("message", "@rx .+", "MESSAGE"),
                              ("noactions", "@rx .+", "NOACTIONS"),
                              ("onehit", "@streq pear", "")]:
        variants.append((f"{family}_{label}", target, op, 2, extra, True))
manifest=[]
for variant,target,op,phase,extra,ctl in variants:
    conf = 'SecRuleEngine On\nSecRequestBodyAccess On\n'
    if ctl:
        conf += 'SecRule REQUEST_HEADERS:Content-Type "@contains application/json" "id:278201,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON"\n'
    acts="" if extra=="NOACTIONS" else ",setvar:'tx.name=%{MATCHED_VAR_NAME}',setvar:'tx.path=%{MATCHED_VAR}',setvar:'tx.hits=+1'"
    message = "hit:%{MATCHED_VAR_NAME}:%{MATCHED_VAR}" if extra=="MESSAGE" else "hit"
    extra=",tag:'tag-%{MATCHED_VAR_NAME}-%{MATCHED_VAR}'" if extra=="MESSAGE" else ("" if extra=="NOACTIONS" else extra)
    conf += f'SecRule {target} "{op}" "id:278202,phase:{phase},pass,log,msg:\'{message}\',logdata:\'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}|%{{TX:name}}|%{{TX:path}}|%{{TX:hits}}\'{acts}{extra}"\n'
    conf += f'SecRule TX:name "@rx .+" "id:278203,phase:{phase},pass,log,msg:\'later\',logdata:\'%{{TX:name}}|%{{TX:path}}|%{{TX:hits}}\'"\n'
    rule = inputs / (variant+".conf")
    rule.write_text(conf)
    for name,body,query,ctype in cases:
        bodyfile=inputs/(name+".body")
        bodyfile.write_text(body)
        uri="/grove"+("?" + query if query else "")
        label=variant+"--"+name
        args=[str(rule),uri,str(bodyfile),ctype,"unused"]
        for engine,binary in [("native","/tmp/t2782-native"),("rust","target/debug/examples/t2782_client")]:
            p=subprocess.run([binary]+args, capture_output=True, text=True)
            (out/(label+"."+engine+".txt")).write_text(p.stdout)
            (out/(label+"."+engine+".stderr")).write_text(p.stderr)
            if p.returncode: raise RuntimeError((label,engine,p.returncode))
            validate(p.stdout, engine)
        native = rows((out/(label+".native.txt")).read_text())
        rust = rows((out/(label+".rust.txt")).read_text())
        manifest.append(dict(case=label,rule=str(rule.relative_to(root)),body=str(bodyfile.relative_to(root)),uri=uri,content_type=ctype,equal=native==rust,native=native,rust=rust))
raw={f.name:f.read_text() for f in out.iterdir() if f.name.endswith((".txt",".stderr"))}
(out/"raw.json").write_text(json.dumps(raw,indent=2)+"\n")
for filename in raw: (out/filename).unlink()
(out/"comparison.json").write_text(json.dumps(manifest,indent=2)+"\n")
print(len(manifest), "cases;",sum(c["equal"] for c in manifest),"equal log projections")
for c in manifest:
    if not c["equal"]: print(c["case"], c["native"][:1], c["rust"][:1])
