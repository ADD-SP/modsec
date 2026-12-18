#!/usr/bin/env python3
"""Deterministic differential verification harness (JSON-lines worker protocol)."""
from __future__ import annotations
import argparse, hashlib, json, random, shlex, subprocess, sys, time
from dataclasses import dataclass, asdict

VERSION = "0.1.0"
VARS = ["REQUEST_METHOD", "REQUEST_URI", "ARGS", "REQUEST_HEADERS", "TX:0"]
OPS = [("streq", "POST"), ("contains", "pear"), ("rx", "^/fruit"), ("beginsWith", "/")]
TRANSFORMS = ["lowercase", "none", "urlDecode"]

@dataclass(frozen=True)
class Case:
    rules: str
    config: str
    initial: dict
    transactions: list
    features: tuple
    mutation: str = "none"
    def canonical(self): return json.dumps(asdict(self), sort_keys=True, separators=(",", ":"))
    def key(self): return hashlib.sha256(self.canonical().encode()).hexdigest()

def generate(seed: int, count: int):
    rng = random.Random(seed)
    for i in range(count):
        op, arg = rng.choice(OPS); var = rng.choice(VARS); transform = rng.choice(TRANSFORMS)
        action = rng.choice(["pass", "deny,status:403", "log"])
        rid = 800000 + i
        rule = f'SecRule {var} "@{op} {arg}" "id:{rid},phase:1,{action},t:{transform},msg:\'rv-{rid}\'"'
        mutation = "none"
        if rng.random() < .12:
            mutation = rng.choice(["missing-id", "bad-phase", "unterminated-quote"])
            if mutation == "missing-id": rule = rule.replace(f"id:{rid},", "")
            elif mutation == "bad-phase": rule = rule.replace("phase:1", "phase:9")
            else: rule += "'"
        method = rng.choice(["GET", "POST", "PEAR"]); uri = rng.choice(["/fruit", "/pear", "/x"])
        yield Case("SecRuleEngine On\n" + rule, "SecRuleEngine On", {},
                   [{"method": method, "uri": uri, "headers": [], "body": ""}],
                   ("rule", "variable:"+var, "operator:"+op, "transform:"+transform, "action:"+action), mutation)

def normalize(value):
    """Normalize only volatile timestamps/addresses/IDs; preserve event ordering and ID linkage."""
    ids = {}
    def walk(x, key=""):
        if isinstance(x, dict): return {k: walk(v, k.lower()) for k,v in sorted(x.items())}
        if isinstance(x, list): return [walk(v, key) for v in x]
        if isinstance(x, str):
            if key in {"timestamp", "time", "hostname", "client_ip"}: return "<volatile>"
            if key in {"unique_id", "transaction_id", "id"}:
                ids.setdefault(x, f"TXID-{len(ids)+1}"); return ids[x]
        return x
    return walk(value)

def reduce_case(case, replay, expected):
    """Deterministic line ddmin; retain only reductions preserving normalized difference."""
    lines = case.rules.splitlines(); granularity = 2
    while len(lines) > 1:
        chunk = max(1, (len(lines)+granularity-1)//granularity); changed = False
        for i in range(0, len(lines), chunk):
            candidate = lines[:i] + lines[i+chunk:]
            trial = Case("\n".join(candidate), case.config, case.initial, case.transactions, case.features, case.mutation)
            if candidate and replay(trial) == expected:
                lines = candidate; granularity = max(2, granularity-1); changed = True; break
        if not changed:
            if granularity >= len(lines): break
            granularity = min(len(lines), granularity*2)
    return Case("\n".join(lines), case.config, case.initial, case.transactions, case.features, case.mutation)

class Worker:
    def __init__(self, command): self.p = subprocess.Popen(shlex.split(command), stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    def run(self, case):
        self.p.stdin.write(case.canonical()+"\n"); self.p.stdin.flush()
        line = self.p.stdout.readline()
        if not line: raise RuntimeError("worker exited without a result")
        return json.loads(line)
    def close(self):
        self.p.stdin.close(); return self.p.wait(timeout=10)

def run(args):
    native, rust = Worker(args.native), Worker(args.rust); seen=set(); outcomes=[]; diffs=[]; failed=0; cov=set(); start=time.monotonic()
    try:
        for case in generate(args.seed,args.count):
            key=case.key()
            if key in seen: continue
            seen.add(key); cov.update(case.features)
            try:
                a=native.run(case); b=rust.run(case)
                na,nb=normalize(a),normalize(b); diff=na!=nb
                outcomes.append({"key":key,"native":a,"rust":b,"normalized_native":na,"normalized_rust":nb,"diff":diff})
                if diff: diffs.append(key)
            except Exception as e:
                failed+=1; outcomes.append({"key":key,"invalid":"worker failure: "+str(e)})
    finally:
        rc=[native.close(),rust.close()]
    elapsed=time.monotonic()-start
    manifest={"version":VERSION,"sha":args.sha,"seed":args.seed,"command":sys.argv,"environment":{"PATH":__import__('os').environ.get('PATH','')},"generated":args.count,"deduplicated":len(seen),"valid_completed":sum("diff" in x for x in outcomes),"failed_invalid":failed,"duplicate_rate":(args.count-len(seen))/max(1,args.count),"coverage":sorted(cov),"differences":diffs,"seconds":elapsed,"pairs_per_second":len(seen)/max(elapsed,1e-9),"worker_exit_codes":rc,"normalization":"sorted object keys; timestamps/host/client address masked; transaction IDs remapped consistently; array event order retained","corpus_sha256":hashlib.sha256("".join(sorted(seen)).encode()).hexdigest(),"outcomes":outcomes}
    open(args.output,"w").write(json.dumps(manifest,indent=2)+"\n")
    print(json.dumps({k:manifest[k] for k in ("generated","valid_completed","failed_invalid","differences","seconds","pairs_per_second")}))
    return 1 if failed or any(rc) else 0

def main():
    p=argparse.ArgumentParser(); p.add_argument("--seed",type=int,required=True); p.add_argument("--count",type=int,default=100); p.add_argument("--sha",required=True); p.add_argument("--native",required=True); p.add_argument("--rust",required=True); p.add_argument("--output",default="manifest.json")
    a=p.parse_args(); return run(a)
if __name__=="__main__": sys.exit(main())
