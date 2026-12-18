"""Materialize private inert author fixtures; never edit the original suite."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
root = Path(sys.argv[1])
root.mkdir(parents=True, exist_ok=True)
original = Path('/opt/modsecurity-3.0.17/test/test-cases/regression/config-update-action-by-id.json')
shutil.copyfile(original, root / original.name)
archive = 'verification/modsecurity-regression/evidence/T2809/minimized-evidence.tar.gz'
reduced = json.loads(subprocess.check_output(['tar', 'xOf', archive, 'T2809/minimized/inputs/minimized.json']))
(root / 'reduced.json').write_text(json.dumps(reduced[2:5], indent=2) + '\n')
cases = []
def add(name, rules, method='GET', headers=None):
    cases.append(dict(enabled=1, title=name, rules=rules,
        request=dict(method=method, uri='/fruit?key=value', headers=headers or [], body=[]),
        response=dict(headers=[], body=[]), expected={}))
for mode in ['On', 'DetectionOnly', 'Off']:
    for phase in [1, 3]:
        for declared in ['deny', 'block']:
            for action in ['allow', 'allow:phase', 'allow:request', 'pass', "redirect:'https://%{request_headers.host}/%{REQUEST_METHOD}'"]:
                for method in ['GET', 'POST']:
                    rules = [f'SecRuleEngine {mode}', f'SecDefaultAction "phase:{phase},deny,log"',
                        f'SecRuleUpdateActionById 283901 "{action}"',
                        f'SecRule REQUEST_METHOD "@streq GET" "id:283901,phase:{phase},{declared},log,msg:\'first\',setvar:TX.fruit=pear"',
                        f'SecAction "id:283902,phase:{phase},pass,log,msg:\'after\'"',
                        'SecRule TX.fruit "@streq pear" "id:283903,phase:4,pass,log,msg:\'side-effect\'"']
                    add(f'{mode}-{phase}-{declared}-{action}-{method}', rules, method, [['Host', 'fruit.invalid']])
for status in [301, 307, 419]:
    add(f'declared-status-{status}', ['SecRuleEngine On', 'SecRuleUpdateActionById 283904 "redirect:\'/fruit\'"',
        f'SecRule REQUEST_METHOD "@streq GET" "id:283904,phase:1,deny,status:{status},log,msg:\'first\'"'])
for actions in [["redirect:'/apple'", 'pass'], ['pass', "redirect:'/pear'"], ['allow:phase', 'pass'],
                ["redirect:'/apple'", "redirect:'/pear'"], ['allow:request', 'allow:phase']]:
    add('repeated-' + '-'.join(actions), ['SecRuleEngine On',
        *[f'SecRuleUpdateActionById 283905 "{a}"' for a in actions],
        'SecRule REQUEST_METHOD "@streq GET" "id:283905,phase:1,deny,log,msg:\'first\'"',
        'SecAction "id:283906,phase:1,pass,log,msg:\'after\'"'])
add('missing-host', ['SecRuleEngine On', 'SecRuleUpdateActionById 283907 "redirect:\'https://%{request_headers.host}/\'"',
    'SecRule REQUEST_METHOD "@streq GET" "id:283907,phase:1,deny"'])
add('secaction', ['SecRuleEngine On', 'SecRuleUpdateActionById 283908 "allow:phase"',
    'SecAction "id:283908,phase:1,deny,log,msg:\'first\'"', 'SecAction "id:283909,phase:1,pass,log,msg:\'after\'"'])
(root / 'variants.json').write_text(json.dumps(cases, indent=2) + '\n')
(root / 'selection.json').write_text(json.dumps([original.name, 'reduced.json', 'variants.json']) + '\n')
print(f'{len(cases)} author variants, 3 reduced counterexamples, 6 untouched originals')
