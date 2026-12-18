#!/usr/bin/env python3
"""Bounded local public-API self-comparison; no generator or oracle instrumentation."""
import json
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'modsecurity-regression'))
import adapt
import paired
import full_inventory

out = Path(sys.argv[1]).resolve()
out.mkdir()
rust = Path(sys.argv[2]).resolve()
native = Path(sys.argv[3]).resolve()
cases = json.loads(Path(__file__).with_name('original-count-inputs.json').read_text())
def case(title, rules):
    return dict(enabled=1,title=title,rules=['SecRuleEngine On']+rules,
                request=dict(method='GET',uri='/count',headers=[['Host','localhost']],body=['']),
                response=dict(headers=[['Content-Type','text/plain']],body=['']),expected=dict(http_code=200))
setup = ['SecAction "id:291800,phase:1,pass,nolog,initcol:ip=orchard"',
         'SecAction "id:291801,phase:1,pass,nolog,setvar:IP.fruit=pear,setvar:IP.empty=\'\'"']
for target, op in [('&IP:fruit','@eq 1'),('&IP:absent','@rx ^0$'),('&ip.EMPTY','@streq 1'),
                   ('&IP','@eq 0'),("&IP:'fruit'",'@eq 0'),('&IP:bad-name','@eq 0'),
                   ('&IP:fruit','!@eq 0'),('&IP:fruit','@unconditionalMatch')]:
    cases.append(case(target+' '+op,setup+[
        f'SecRule {target} "{op}" "id:291802,phase:1,pass,log,logdata:\'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}\'"']))
cases.append(case('transformed-capture-chain',setup+[
    'SecRule &IP:fruit "@rx ^(31)$" "id:291802,phase:1,pass,nolog,t:hexEncode,capture,chain"',
    'SecRule TX:1 "@streq 31" "setvar:TX.chained=yes"',
    'SecRule TX:chained "@streq yes" "id:291803,phase:1,pass,log,logdata:chain-confirmed"']))
for target in ['&IP:', '&IP:%{TX.key}', '&IP:/fruit/']:
    cases.append(case('error-or-held-'+target,setup+[
        f'SecRule {target} "@eq 0" "id:291802,phase:1,pass,log,msg:matched"']))
# Native-accepted, Rust-rejected regex selector deliberately stays in results.
(out/'inputs.json').write_text(json.dumps(cases,indent=2)+'\n')
runner=full_inventory.IsolatedRunner(out,[rust,native])
try:
    results=[paired.replay(r,rust,native,full=runner) for r in adapt.extract(out/'inputs.json')]
    (out/'raw-and-observed.jsonl').write_text(''.join(json.dumps(r)+'\n' for r in results))
    summaries=[]
    for r in results:
        sides={s:dict(kind=e.get('actual',{}).get('kind'),messages=e.get('actual',{}).get('messages'),stages=e.get('actual',{}).get('stages'),fault=e.get('fault')) for s,e in r['sides'].items()}
        summaries.append(dict(title=r['metadata']['title'],comparison=r.get('comparison'),sides=sides,fault=r.get('fault')))
    (out/'normalized.json').write_text(json.dumps(summaries,indent=2)+'\n')
    (out/'isolation.json').write_text(json.dumps(dict(commands=runner.commands,environment=runner.environment_files,capabilities=runner.capabilities),indent=2)+'\n')
    for s in summaries: print(json.dumps(s))
finally:
    runner.close()
