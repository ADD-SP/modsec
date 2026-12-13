#!/usr/bin/env python3
"""Deterministic, dependency-free ModSecurity rule fixture generator.

This deliberately emits a documented grammar subset; it is a test driver, not
an implementation of the parser under test. Seeds and generated cases are stable.
"""
import argparse
import json
import random
import sys

VARS = ["ARGS", "ARGS_NAMES", "REQUEST_METHOD", "REQUEST_URI", "REQUEST_HEADERS:Host", "TX:score"]
OPS = [("@streq", "alpha"), ("@contains", "test"), ("@rx", "^/item[0-9]+$"), ("@eq", "7"), ("@beginsWith", "abc")]
TRANSFORMS = ["t:none", "t:lowercase", "t:trim", "t:removeWhitespace", "t:urlDecode"]
ACTIONS = ["pass", "deny", "log", "capture", "setvar:tx.score=+1", "nolog"]

def quote(s):
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'

def case(r, i):
    kind = r.randrange(6)
    rid = 100000 + i
    if kind == 0:
        var = r.choice(VARS); op, val = r.choice(OPS)
        acts = ["id:" + str(rid), r.choice(ACTIONS), r.choice(TRANSFORMS)]
        rule = f"SecRule {var} \"{op} {val}\" \"{','.join(acts)}\""
        tx = {"REQUEST_METHOD": "GET", "REQUEST_URI": "/item7", "REQUEST_HEADERS:Host": "example.test", "ARGS": "alpha", "ARGS_NAMES": "q", "TX:score": "7"}
        return {"kind":"transaction", "rules":rule, "transactions":[tx]}
    if kind == 1:
        target = r.choice(["REQUEST_URI", "ARGS", "REQUEST_HEADERS:Host"])
        return {"kind":"transaction", "rules":f'SecAction "id:{rid},pass,setvar:tx.score=+1"\nSecRule {target} "@rx .*" "id:{rid+1},pass,t:lowercase"', "transactions":[{"REQUEST_URI":"/X","ARGS":"abc","REQUEST_HEADERS:Host":"LOCAL"}]}
    if kind == 2:
        return {"kind":"transaction", "rules":f'SecRule {r.choice(VARS)} "@streq x" "id:{rid},chain,pass"\n SecRule {r.choice(VARS)} "@contains a" "t:trim"', "transactions":[{"ARGS":"x","REQUEST_URI":"a"}]}
    if kind == 3:
        # malformed mutations exercise rejection and diagnostics
        valid = f'SecRule ARGS "@streq x" "id:{rid},pass"'
        mutations = [valid.replace('SecRule', 'SecRulx'), valid.replace('"@streq x"', '"@unknown x"'), valid.replace(f'id:{rid}', 'id:not-a-number'), valid.replace('ARGS', 'NO_SUCH_COLLECTION')]
        return {"kind":"load", "rules":r.choice(mutations)}
    if kind == 4:
        return {"kind":"load", "rules":f'SecMarker mark{rid}\nSecRule REQUEST_URI "@rx ^/" "id:{rid},pass,skipAfter:mark{rid}"'}
    return {"kind":"transaction", "rules":f'SecRule REQUEST_METHOD "@streq POST" "id:{rid},deny,status:403"', "transactions":[{"REQUEST_METHOD":r.choice(["GET","POST"]),"REQUEST_URI":"/"}]}

def main():
    p=argparse.ArgumentParser(); p.add_argument("--seed",type=int,required=True); p.add_argument("--count",type=int,default=100); p.add_argument("--mutations",action="store_true")
    a=p.parse_args(); r=random.Random(a.seed)
    for i in range(a.count):
        obj=case(r,i)
        if a.mutations and obj.get("kind")=="transaction":
            # Keep executable cases but add a deterministic malformed variant occasionally.
            if i % 11 == 0: obj={"kind":"load","rules":obj["rules"]+"\nSecRule"}
        print(json.dumps({"seed":a.seed,"index":i,"case":obj},sort_keys=True))
if __name__ == "__main__": main()
