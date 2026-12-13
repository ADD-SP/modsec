#!/usr/bin/env python3
"""Batch differential harness for isolated local reference/engine adapters.

Each adapter receives newline-delimited case JSON on stdin and must return one
JSON value per line. Raw inputs and outputs are retained in the report.
"""
import argparse, json, subprocess, sys

def invoke(cmd, lines):
    p=subprocess.run(cmd, input="\n".join(lines)+"\n", text=True, capture_output=True, check=False)
    if p.returncode: raise RuntimeError(f"adapter {cmd!r} exited {p.returncode}: {p.stderr[-2000:]}")
    out=p.stdout.splitlines()
    if len(out)!=len(lines): raise RuntimeError(f"adapter returned {len(out)} lines for {len(lines)} cases")
    try: return [json.loads(x) for x in out]
    except json.JSONDecodeError as e: raise RuntimeError(f"adapter emitted invalid JSON: {e}") from e

def minimize(case, ref_cmd, cand_cmd):
    """Greedy delta reduction retaining a mismatch; originals remain in report."""
    def differs(obj):
        line=json.dumps(obj,sort_keys=True,separators=(",",":"))
        return invoke(ref_cmd,[line])[0] != invoke(cand_cmd,[line])[0]
    current=case
    if "rules" in current:
        lines=current["rules"].splitlines(); changed=True
        while changed and len(lines)>1:
            changed=False
            for i in range(len(lines)):
                trial=lines[:i]+lines[i+1:]; obj=dict(current,rules="\n".join(trial))
                if trial and differs(obj): lines=trial; current=obj; changed=True; break
    if current.get("transactions"):
        txs=[]
        for tx in current["transactions"]:
            tx=dict(tx)
            for key in list(tx):
                trial=dict(tx); del trial[key]; obj=dict(current,transactions=txs+[trial]+current["transactions"][len(txs)+1:])
                if differs(obj): tx=trial; current=obj
            txs.append(tx)
        current=dict(current,transactions=txs)
    return current

def main():
    p=argparse.ArgumentParser(); p.add_argument("--reference",nargs="+",required=True); p.add_argument("--candidate",nargs="+",required=True); p.add_argument("--input",required=True); p.add_argument("--report",default="oracle1-report.jsonl")
    a=p.parse_args(); raw=open(a.input,encoding="utf8").read().splitlines(); cases=[]
    for n,line in enumerate(raw,1):
        x=json.loads(line); cases.append(json.dumps(x["case"],sort_keys=True,separators=(",",":")))
    # One process per side, not per fixture. Output records preserve originals.
    ref=invoke(a.reference,cases); cand=invoke(a.candidate,cases); diffs=0
    with open(a.report,"w",encoding="utf8") as f:
        for i,(src,x,y) in enumerate(zip(raw,ref,cand)):
            original=json.loads(src); rec={"index":i,"input":original,"reference_raw":x,"candidate_raw":y,"compatible":x==y}
            if x!=y:
                diffs+=1
                rec["minimized_case"]=minimize(original["case"],a.reference,a.candidate)
            f.write(json.dumps(rec,sort_keys=True)+"\n")
    print(json.dumps({"cases":len(cases),"differences":diffs,"report":a.report}))
    return 1 if diffs else 0
if __name__=="__main__":
    try: sys.exit(main())
    except (OSError,ValueError,RuntimeError) as e: print(f"oracle1: {e}",file=sys.stderr); sys.exit(2)
