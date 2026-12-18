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
out.mkdir(parents=True, exist_ok=True)
inputs = root / "inputs"
inputs.mkdir(exist_ok=True)
inputs = root / "inputs"
inputs.mkdir(exist_ok=True)
cases = [
("original_query", "", "apple=pear&berry=plum&apple=lime", "application/x-www-form-urlencoded"),
("original_form", "apple=pear&berry=plum&apple=lime", "", "application/x-www-form-urlencoded"),
("combined", "apple=melon&citrus=orange&apple=grape", "Apple=pear&berry=plum&apple=lime", "application/x-www-form-urlencoded"),
("anchored", "apple=melon&citrus=orange", "Apple=&berry=plum&apple=lime", "application/x-www-form-urlencoded"),
("form_anchor", "Apple=&berry=plum&apple=lime", "", "application/x-www-form-urlencoded"),
("cross_case", "APPLE=melon&berry=plum", "apple=pear&citrus=lime", "application/x-www-form-urlencoded"),
("distinct", "citrus=orange&date=fig", "apple=pear&berry=plum", "application/x-www-form-urlencoded"),
("equal_values", "apple=pear&citrus=pear&apple=pear", "apple=pear&berry=pear&apple=pear", "application/x-www-form-urlencoded"),
("empty_key", "=melon&berry=plum&=grape", "=pear&citrus=lime", "application/x-www-form-urlencoded"),
("encoded", "a%70ple=melon&citrus=orange", "Apple=pear&berry=plum&apple=lime", "application/x-www-form-urlencoded"),
("one", "apple=pear", "", "application/x-www-form-urlencoded"),
("empty", "", "", "application/x-www-form-urlencoded"),
("miss", "apple=&berry=", "apple=&citrus=", "application/x-www-form-urlencoded"),
("text_control", "apple=pear&berry=plum&apple=lime", "apple=quince", "text/plain"),
]
variants = [(f"phase{p}", "ARGS", "@rx .+", p, "", False) for p in [1,2,3,5]]
for label, target, op, extra in [
    ("lower", "args", "@rx .+", ""),
    ("capture", "ARGS", "@rx (.+)", ",capture"),
    ("capture_noactions", "ARGS", "@rx (.+)", "CAPTURE_NOACTIONS"),
    ("upper_capture", "ARGS", "@rx (.+)", ",t:uppercase,capture"),
    ("upper", "ARGS", "@rx .+", ",t:uppercase"),
    ("message", "ARGS", "@rx .+", "MESSAGE"),
    ("noactions", "ARGS", "@rx .+", "NOACTIONS"),
    ("onehit", "ARGS", "@streq pear", ""),
    ("contains", "ARGS", "@contains p", ""),
]:
    variants.append((label, target, op, 2, extra, False))
manifest=[]
for variant,target,op,phase,extra,ctl in variants:
    conf = 'SecRuleEngine On\nSecRequestBodyAccess On\n'
    if ctl:
        conf += 'SecRule REQUEST_HEADERS:Content-Type "@contains application/json" "id:278201,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON"\n'
    acts="" if extra in ("NOACTIONS", "CAPTURE_NOACTIONS") else ",setvar:'tx.name=%{MATCHED_VAR_NAME}',setvar:'tx.path=%{MATCHED_VAR}',setvar:'tx.hits=+1',setvar:'tx.trail=%{TX:trail}>%{MATCHED_VAR_NAME}~%{MATCHED_VAR}'"
    message = "hit:%{MATCHED_VAR_NAME}:%{MATCHED_VAR}" if extra=="MESSAGE" else "hit"
    extra=",tag:'tag-%{MATCHED_VAR_NAME}-%{MATCHED_VAR}'" if extra=="MESSAGE" else ("" if extra=="NOACTIONS" else (",capture" if extra=="CAPTURE_NOACTIONS" else extra))
    conf += f'SecRule {target} "{op}" "id:278202,phase:{phase},pass,log,msg:\'{message}\',logdata:\'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}|%{{TX:name}}|%{{TX:path}}|%{{TX:hits}}|%{{TX:trail}}|%{{TX:0}}|%{{TX:1}}\'{acts}{extra}"\n'
    conf += f'SecRule TX:name "@rx .+" "id:278203,phase:{phase},pass,log,msg:\'later\',logdata:\'%{{TX:name}}|%{{TX:path}}|%{{TX:hits}}|%{{TX:trail}}|%{{TX:0}}|%{{TX:1}}\'"\n'
    rule = inputs / (variant+".conf")
    rule.write_text(conf)
    for name,body,query,ctype in cases:
        bodyfile=inputs/(name+".body")
        bodyfile.write_text(body)
        uri="/grove"+("?" + query if query else "")
        label=variant+"--"+name
        args=[str(rule),uri,str(bodyfile),ctype,"unused"]
        for engine,binary in [("native",sys.argv[2] if len(sys.argv)>2 else "/tmp/t2782-native"),("rust",sys.argv[3] if len(sys.argv)>3 else "target/debug/examples/t2782_client")]:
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
