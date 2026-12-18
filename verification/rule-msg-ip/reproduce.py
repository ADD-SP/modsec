#!/usr/bin/env python3
"""Capture targeted local public-API execution/message pairs; not full equivalence."""
import argparse
import copy
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'modsecurity-regression'))
import adapt
import paired
import full_inventory


def cases(original_path):
    variants=[('literal','plum','RULE.msg','plum'),('dynamic','fruit-%{TX.fruit}','RULE.msg','fruit-pear'),('missing','fruit-%{TX.absent}','RULE.msg','fruit-'),('colon','plum','RULE:msg','plum'),('lower','plum','rule.msg','plum'),('upper-member','plum','RULE.MSG',''),('absent',None,'RULE.msg',''),('secaction','plum','RULE.msg','')]
    cases=[]
    for name,msg,selector,expected in variants:
     actions='id:289601,phase:1,pass,nolog'+('' if msg is None else f",msg:'{msg}'")+f',setvar:IP.copy=%{{{selector}}}'
     writer=f'SecAction "{actions}"' if name=='secaction' else f'SecRule REQUEST_METHOD "@streq POST" "{actions}"'
     cases.append(dict(enabled=1,title=name,rules=['SecRuleEngine On','SecAction "id:289600,phase:1,pass,nolog,setvar:TX.fruit=pear"',writer,'SecAction "id:289602,phase:1,pass,log,msg:read,logdata:\'%{IP.copy}\'"'],request=dict(method='POST',uri='/fruit',headers=[],body=['']),response=dict(headers=[],body=['']),expected=dict(http_code=200)))
    for name, writer, setup in [
     ('updated', 'SecRule REQUEST_METHOD "@streq POST" "id:289601,phase:1,pass,nolog,msg:old,setvar:IP.copy=%{RULE.msg}"', ['SecRuleUpdateActionById 289601 "msg:new-%{TX.fruit}"']),
     ('chain', 'SecRule REQUEST_METHOD "@streq POST" "id:289601,phase:1,pass,nolog,msg:parent-%{TX.fruit},chain"', ['SecRule REQUEST_URI "@streq /fruit" "setvar:IP.copy=%{RULE.msg}"']),
     ('regex-tx', 'SecRule TX:/fruit/ "@streq pear" "id:289601,phase:1,pass,nolog,msg:value-%{MATCHED_VAR},setvar:IP.copy=%{RULE.msg}"', []),
     ('single-pass', 'SecRule REQUEST_METHOD "@streq POST" "id:289601,phase:1,pass,nolog,msg:%{REQUEST_HEADERS:X-Fruit},setvar:IP.copy=%{RULE.msg}"', []),
    ]:
     cases.append(dict(enabled=1,title=name,rules=['SecRuleEngine On','SecAction "id:289600,phase:1,pass,nolog,setvar:TX.fruit=pear"',writer]+setup+['SecAction "id:289602,phase:1,pass,log,msg:read,logdata:\'%{IP.copy}\'"'],request=dict(method='POST',uri='/fruit',headers=[['X-Fruit','%{TX.fruit}']],body=['']),response=dict(headers=[],body=['']),expected=dict(http_code=200)))
    original=json.loads(original_path.read_text())[6]
    readback=copy.deepcopy(original)
    readback['title']='original-readback-derivative'
    readback['rules'].append('SecAction "id:289602,phase:3,pass,log,msg:read,logdata:\'%{IP.block_reason}\'"')
    cases.append(readback)
    # The predicate observes stored bytes without logdata's independent re-expansion.
    for case in cases:
     if case['title']=='single-pass':
      case['rules'].append('SecRule IP:copy "@rx ^%[{]TX[.]fruit[}]$" "id:289603,phase:1,pass,log,msg:literal-confirmed"')
    # Exact screened original: no expectations or rules edited.
    cases.append(original)
    return cases


def classify(result):
    """Require reliable completion before comparing the targeted projections."""
    if result.get('fault'):
        return 'fault'
    projections = []
    for side in ('native', 'rust'):
        entry = result.get('sides', {}).get(side, {})
        actual = entry.get('actual', {})
        if (entry.get('raw', {}).get('returncode') != 0
                or entry.get('execution_evidence', {}).get('termination') != 'all_phases_observed'
                or not isinstance(actual.get('messages'), list)
                or not isinstance(actual.get('http_code'), int)):
            return 'fault'
        projections.append((actual['http_code'], actual['messages']))
    return 'match' if projections[0] == projections[1] else 'difference'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('output', type=Path)
    parser.add_argument('--rust', type=Path, default=Path('target/debug/modsec-reference-regression-replay'))
    parser.add_argument('--native', type=Path, default=Path('/tmp/t2896-native'))
    parser.add_argument('--original', type=Path, default=Path('/opt/modsecurity-3.0.17/test/test-cases/regression/variable-RULE.json'))
    args = parser.parse_args()
    out = args.output
    out.mkdir()
    inputs = out / 'inputs.json'
    inputs.write_text(json.dumps(cases(args.original), indent=2) + '\n')
    rust, native = args.rust.resolve(), args.native.resolve()
    runner = full_inventory.IsolatedRunner(out, [rust, native])
    try:
        results = [paired.replay(record, rust, native, full=runner) for record in adapt.extract(inputs)]
        (out / 'results.jsonl').write_text(''.join(json.dumps(result) + '\n' for result in results))
        (out / 'isolation.json').write_text(json.dumps(dict(commands=runner.commands, environment_files=runner.environment_files), indent=2))
        summaries = []
        for result in results:
            summary = dict(title=result['metadata']['title'], verdict=classify(result),
                           sides={side: {key: result['sides'][side].get('actual', {}).get(key)
                                         for key in ('http_code', 'messages')}
                                  for side in ('native', 'rust')})
            summaries.append(summary)
            print(json.dumps(summary))
        (out / 'summary.json').write_text(json.dumps(summaries, indent=2) + '\n')
        return 0 if all(classify(result) == 'match' for result in results) else 1
    finally:
        runner.close()


if __name__ == '__main__':
    sys.exit(main())
