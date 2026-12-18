#!/usr/bin/env python3
"""Fixed offline synthetic receipts; these are author checks, not independent proof."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess


def cases():
    rows = []
    for kind in ('SecRule REQUEST_METHOD "@streq GET"', 'SecAction'):
        for actions in ('drop', 'drop,status:409', 'drop,status:200', 'drop,pass',
                        'pass,drop', 'drop,allow', 'redirect:/fruit,drop',
                        'drop,redirect:https://example.invalid/fruit',
                        'redirect:/fruit,pass', 'redirect:/fruit,allow',
                        "redirect:'https://example.invalid/%{REQUEST_METHOD}'",
                        "redirect:'//example.invalid/%{TX.fruit}'",
                        "redirect:'fruit/%{TX.absent}/pear'",
                        'redirect://example.invalid/fruit', 'redirect:fruit/pear',
                        'redirect:/fruit,status:308', 'redirect:/fruit,status:307',
                        'redirect', "redirect:''", 'drop:pear',
                        'redirect:/fruit/%{UNKNOWN}'):
            rows.append((f'{kind}:{actions}', 'SecRuleEngine On\nSecAction "id:284010,phase:1,setvar:tx.fruit=apple"\n'
                         + f'{kind} "id:284011,phase:1,{actions}"\n'))
    # Main #1383's member resolver is also used by ordinary redirects.
    for kind in ('SecRule REQUEST_METHOD "@streq GET"', 'SecAction'):
        for selector in ('ARGS.param1', 'ARGS:param1', 'ARGS.absent', 'ARGS:absent'):
            rows.append((f'member:{kind}:{selector}',
                         'SecRuleEngine On\n'
                         + f"{kind} \"id:284011,phase:1,redirect:'https://example.invalid/%{{{selector}}}'\"\n"))
    for mode in ('DetectionOnly', 'Off'):
        for action in ('drop', 'redirect:https://example.invalid/fruit'):
            rows.append((mode + ':' + action, f'SecRuleEngine {mode}\nSecRule REQUEST_METHOD "@streq GET" "id:284011,phase:1,{action}"\n'))
    for status in (307, 406):
        rows.append((f'default:{status}', f'SecRuleEngine On\nSecDefaultAction "phase:1,deny,status:{status}"\nSecRule REQUEST_METHOD "@streq GET" "id:284011,phase:1,redirect:/fruit,block"\n'))
    # Ordinary widened declarations combined with bounded load-time updates.
    for kind in ('SecRule REQUEST_METHOD "@streq GET"', 'SecAction'):
        for declared in ('drop', 'redirect:https://example.invalid/fruit',
                         "redirect:'https://example.invalid/%{TX.fruit}'"):
            for update in ('pass', 'allow',
                           "redirect:'https://example.invalid/%{REQUEST_METHOD}'"):
                rows.append((f'update:{kind}:{declared}:{update}',
                             'SecRuleEngine On\n'
                             + f'SecRuleUpdateActionById 284011 "{update}"\n'
                             + f'{kind} "id:284011,phase:1,{declared},status:307"\n'))
    # Rule text is copied unchanged from these original cases; full original
    # transactions and assertions are separately run through paired.py.
    root = Path('/opt/modsecurity-3.0.17/test/test-cases/regression')
    for file, indexes in [('actions.json', (2, 3)), ('action-disruptive.json', (6,))]:
        original = json.loads((root / file).read_text())
        for index in indexes:
            rows.append((f'{file}#{index}', '\n'.join(original[index - 1]['rules']) + '\n'))
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--native', required=True, type=Path)
    parser.add_argument('--rust', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    results = []
    for index, (name, source) in enumerate(cases()):
        path = args.output / f'{index:03}.rules'
        path.write_text(source)
        row = {'name': name, 'sha256': hashlib.sha256(source.encode()).hexdigest()}
        for label, binary in [('native', args.native), ('rust', args.rust)]:
            command = [str(binary.resolve()), str(path.resolve())]
            result = subprocess.run(command, capture_output=True, text=True, check=True)
            row[label] = {'command': command, 'stdout': result.stdout, 'stderr': result.stderr}
            if label == 'native' and 'ModSecurity v3.0.17' not in result.stdout:
                raise RuntimeError('unexpected native version')
            lines = result.stdout.splitlines()
            row[label]['projection'] = [line for line in lines if line.startswith(('load\t', 'intervention\t'))]
        row['same'] = row['native']['projection'] == row['rust']['projection']
        results.append(row)
    (args.output / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
    differences = [row['name'] for row in results if not row['same']]
    print(json.dumps({'cases': len(results), 'differences': differences}))
    return bool(differences)


if __name__ == '__main__':
    raise SystemExit(main())
