#!/usr/bin/env python3
"""Check direct native observations, preserving nonmatches as explicit outcomes."""
import json
import re
from pathlib import Path
outcomes = {}
for case in Path('raw.txt').read_text().split('CASE ')[1:]:
    name = case.splitlines()[0]
    messages = [x for x in case.splitlines() if x.startswith('MESSAGE ')]
    joined = '\n'.join(messages)
    matched = {int(re.search(r'id=(\d+)', x)[1]) for x in messages}
    rules = case.split('RULES_BEGIN\n')[1].split('RULES_END')[0]
    observations = []
    for line in rules.splitlines():
        if not line.startswith(('SecRule ', 'SecAction ')):
            continue
        ident = int(re.search(r'id:(\d+)', line)[1])
        observations.append({'id': ident, 'rule': line, 'matched': ident in matched})
    counts = {c: int(n) for c, n in re.findall(r'msg=probe &(ARGS(?:_POST|_GET)?(?:_NAMES)?) @eq ([0-3]) data=', joined)}
    expected = {'json-enabled': (3,0,1), 'json-body-only': (2,0,0),
                'json-nested-enabled': (3,0,1), 'form': (3,2,1),
                'form-literal-json-prefix': (3,2,1), 'json-disabled': (1,0,1),
                'query-only': (1,0,1)}[name]
    for suffix in ('', '_NAMES'):
        assert tuple(counts[c + suffix] for c in ('ARGS', 'ARGS_POST', 'ARGS_GET')) == expected, (name, counts)
    assert 'BODY 1\n' in case and 'HEADERS 1\n' in case
    assert 'INTERVENTION 0 status=200 disruptive=0' in case
    assert re.search(r'LOAD (20[7-8]) ERROR \n', case), name
    if name.startswith('json-') and name not in ('json-disabled',):
        assert 'msg=macro REQBODY_PROCESSOR=[JSON]' in joined
        assert 'msg=macro REQBODY_ERROR=[0]' in joined
        assert 'msg=macro REQBODY_PROCESSOR_ERROR=[0]' in joined
        assert 'msg=probe ARGS @streq red ' in joined
        assert 'msg=probe ARGS_POST @rx' not in joined
        assert 'msg=probe ARGS_POST_NAMES @rx' not in joined
        assert 'msg=macro ARGS_POST=[]' in joined
        assert 'msg=macro ARGS_POST_NAMES=[]' in joined
        key = 'json.basket.apple' if name == 'json-nested-enabled' else 'json.apple'
        assert f'msg=probe ARGS_NAMES @streq {key} ' in joined
        assert f'msg=probe ARGS:{key} @rx .* ' in joined
        assert f'msg=probe &ARGS_POST:{key} @eq 0 ' in joined
        assert f'msg=probe &ARGS_POST_NAMES:{key} @eq 0 ' in joined
    if name in ('form', 'form-literal-json-prefix'):
        key = 'apple' if name == 'form' else 'json.apple'
        assert 'msg=probe ARGS_POST @streq red ' in joined
        assert f'msg=probe ARGS_POST_NAMES @streq {key} ' in joined
        assert f'msg=macro ARGS_POST:{key}=[red]' in joined
        assert f'msg=macro ARGS_POST_NAMES:{key}=[{key}]' in joined
    outcomes[name] = {'counts': counts, 'rules': observations, 'raw_messages': messages}
Path('outcomes.json').write_text(json.dumps(outcomes, indent=2) + '\n')
print(f'PASS: {len(outcomes)} cases; {sum(len(c["rules"]) for c in outcomes.values())} loaded probes/actions; explicit matched/nonmatched outcomes in outcomes.json')
