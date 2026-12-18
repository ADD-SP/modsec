#!/usr/bin/env python3
"""Local ordinary public-API RESOURCE-key cases, not an upstream fixture rewrite."""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'modsecurity-regression'))
import adapt
import paired
import full_inventory


def cases():
    variants = [
        ('query-dot', 'initcol:resource=%{ARGS.basket}', '/?basket=pear', [], 'pear'),
        ('query-last', 'setrsc:%{ARGS:basket}', '/?basket=fig&basket=pear', [], 'pear'),
        ('query-get', 'initcol:resource=%{ARGS_GET:basket}', '/?basket=pear', [], 'pear'),
        ('cookie-dot', 'setrsc:%{REQUEST_COOKIES.basket}', '/', [['Cookie', 'basket=pear']], 'pear'),
        ('cookie-last', 'initcol:resource=%{REQUEST_COOKIES:basket}', '/', [['Cookie', 'basket=fig; basket=pear']], 'pear'),
        ('missing', 'setrsc:%{ARGS:missing}', '/', [], '%{REQUEST_HEADERS:X-Absent}'),
        ('literal-value', 'initcol:resource=%{REQUEST_HEADERS:X-Basket}', '/', [['X-Basket', '%{TX.inner}'], ['Cookie', 'basket=%{TX.inner}']], '%{REQUEST_COOKIES:basket}'),
        ('header-last', 'initcol:resource=%{REQUEST_HEADERS.X-Basket}', '/', [['X-Basket', 'fig'], ['X-Basket', 'pear']], 'pear'),
    ]
    for name, action, uri, headers, expected in variants:
        yield dict(enabled=1, title=name, rules=[
            'SecRuleEngine On',
            'SecAction "id:288405,phase:1,pass,nolog,setvar:tx.inner=wrong"',
            f'SecAction "id:288401,phase:1,pass,nolog,{action}"',
            'SecAction "id:288404,phase:1,pass,nolog,setvar:resource.fruit=plum"',
            f'SecAction "id:288402,phase:1,pass,nolog,setrsc:{expected}"',
            'SecRule RESOURCE:fruit "@streq plum" "id:288403,phase:1,deny,status:418,log,msg:fruit-key-confirmed"',
        ], request=dict(method='GET', uri=uri, headers=headers, body=['']),
            response=dict(headers=[], body=['']), expected=dict(http_code=418))


def confirmed(result):
    """A status alone cannot turn a load/phase/adapter failure into a pass."""
    if result.get('fault') or result.get('held_reasons'):
        return False
    for side in ('native', 'rust'):
        entry = result.get('sides', {}).get(side, {})
        actual = entry.get('actual', {})
        if entry.get('raw', {}).get('returncode') != 0 or actual.get('kind') not in ('execution', 'rejection'):
            return False
        if actual.get('http_code') != 418 or entry.get('execution_evidence', {}).get('termination') != 'all_phases_observed':
            return False
    return True


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--rust', type=Path, required=True)
    parser.add_argument('--native', type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    inputs = args.output / 'synthetic.json'
    inputs.write_text(json.dumps(list(cases()), indent=2) + '\n')
    runner = full_inventory.IsolatedRunner(args.output, [args.rust.resolve(), args.native.resolve()])
    try:
        results = [paired.replay(record, args.rust.resolve(), args.native.resolve(), full=runner)
                   for record in adapt.extract(inputs)]
        (args.output / 'results.jsonl').write_text(''.join(json.dumps(r) + '\n' for r in results))
        (args.output / 'isolation.json').write_text(json.dumps(dict(commands=runner.commands, environment_files=runner.environment_files), indent=2))
        for result in results:
            print(result['metadata']['title'], {side: result['sides'][side].get('actual', {}).get('http_code') for side in ('native', 'rust')})
        return 0 if all(confirmed(r) for r in results) else 1
    finally:
        runner.close()


if __name__ == '__main__':
    sys.exit(main())
