"""Ordinary offline v3.0.17 action fixtures; no network or file actions."""
import json
from pathlib import Path
import subprocess
root = Path(__file__).parent
def frame(rules):
    h = lambda s: s.encode().hex()
    return "\n".join([h("ordinary.conf"), str(len(rules.splitlines())),
        *map(h, rules.splitlines()), h("GET"), h("/path1?key=value"), h("1.1"),
        h("127.0.0.1"), "12345", h("127.0.0.1"), "80",
        "0", h(""), "0", h(""), h("HTTP/1.1")])+"\n"
def run(name, rules):
    (root / (name+".conf")).write_text(rules)
    data=frame(rules)
    (root / (name+".frame")).write_text(data)
    result=subprocess.run(["/tmp/t2785-native"],input=data,text=True,capture_output=True,check=True)
    (root/(name+".native")).write_text(result.stdout)
    print(name, "\n".join(l for l in result.stdout.splitlines() if not l.startswith(("debug","error"))))
for allow in ["allow", "allow:request", "allow:phase", "allow:PHASE", "allow:", "allow:bogus"]:
    rules="SecRuleEngine On\nSecAction \"phase:1,id:101,"+allow+",msg:'allowed'\"\n"
    for phase in range(1,6):
        rules+=f'SecAction "phase:{phase},id:{200+phase},pass,msg:\'p{phase}\'"\n'
    run(allow.replace(":","-"),rules)
for mode in ["On","DetectionOnly","Off"]:
    run("mode-"+mode, f'SecRuleEngine {mode}\nSecAction "phase:1,id:101,allow,msg:\'allowed\'"\nSecAction "phase:1,id:102,pass,msg:\'after\'"\n')
for extra in ["block", "block,deny", "deny,block","block,pass"]:
    run(extra.replace(",","-"),f'SecRuleEngine On\nSecDefaultAction "phase:1,log,{extra},status:400"\nSecRule REQUEST_URI "@contains path1" "phase:1,block,id:5"\n')
for kind in ["deny", "block", "allow", "allow:request", "allow:phase"]:
    run("secrule-"+kind.replace(":","-"),f'SecRuleEngine On\nSecDefaultAction "phase:1,deny,log,status:418"\nSecRule REQUEST_METHOD "@streq GET" "id:101,phase:1,{kind},msg:\'match\'"\nSecAction "id:102,phase:1,pass,msg:\'after\'"\n')
for action in ["allow,deny","deny,allow","allow,pass","pass,allow"]:
    run("mixed-"+action.replace(",","-"),f'SecRuleEngine On\nSecAction "id:101,phase:1,{action},status:417,msg:\'first\'"\nSecAction "id:102,phase:1,pass,msg:\'after\'"\n')
for action in ["deny", "block", "allow:phase", "allow:request"]:
    run("standalone-default-"+action.replace(":","-"),f'SecRuleEngine On\nSecDefaultAction "phase:1,deny,log,status:418"\nSecAction "id:101,phase:1,{action},msg:\'first\'"\nSecAction "id:102,phase:1,pass,msg:\'after\'"\n')
for control in ["On","DetectionOnly","Off"]:
    run("ctl-"+control,f'SecRuleEngine On\nSecAction "id:101,phase:1,ctl:ruleEngine={control},allow,msg:\'first\'"\nSecAction "id:102,phase:1,pass,msg:\'after\'"\n')
# Original immutable rule texts and predicates, ordinary replacement transaction.
for filename in ["action-allow.json", "action-block.json"]:
    original=Path("/opt/modsecurity-3.0.17/test/test-cases/regression")/filename
    for index, case in enumerate(json.loads(original.read_text()),1):
        run("original-"+filename.removesuffix(".json")+f"-{index}", "\n".join(case["rules"])+"\n")
        (root/("original-"+filename.removesuffix(".json")+f"-{index}.expected.json")).write_text(json.dumps(case["expected"],indent=2)+"\n")
for operator in ["@streq GET", "@validateByteRange 65-70"]:
    for block in ["", ",block"]:
        run("act001-"+("streq" if "streq" in operator else "validator")+("-block" if block else "-none"),
            f'SecRuleEngine On\nSecDefaultAction "phase:1,deny,status:418,log"\nSecRule REQUEST_METHOD "{operator}" "id:301,phase:1{block},msg:\'matched\'"\nSecAction "id:302,phase:1,pass,msg:\'after\'"\n')
