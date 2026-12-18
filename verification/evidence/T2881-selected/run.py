#!/usr/bin/env python3
"""Local benign selected-argument fixtures; exact callback/retained comparison."""
import json, pathlib, subprocess, sys
ROOT = pathlib.Path(__file__).resolve().parent

def rows(value):
    return [line for line in value.splitlines() if line.startswith(('callback\t', 'retained\t'))]

def validate(p, engine):
    expected = 'phases\t1\t1' if engine == 'native' else 'phases\tContinue\tContinue'
    if p.returncode != 0 or not p.stdout.startswith('accepted\n') or expected not in p.stdout.splitlines():
        raise RuntimeError((engine, p.returncode, p.stdout, p.stderr))

def self_test():
    good = subprocess.CompletedProcess([], 0, 'accepted\ncallback\thit\tpear\t\nphases\t1\t1\n', '')
    validate(good, 'native')
    assert rows(good.stdout) == ['callback\thit\tpear\t']
    assert rows(good.stdout) != rows(good.stdout.replace('pear', 'plum'))
    for p in [subprocess.CompletedProcess([], 7, good.stdout, ''), subprocess.CompletedProcess([], 0, 'rejected\n', ''), subprocess.CompletedProcess([], 0, good.stdout.replace('1\t1', '1\t0'), '')]:
        try:
            validate(p, 'native')
        except RuntimeError:
            pass
        else:
            raise AssertionError('fault control accepted')
    assert subprocess.run([sys.executable, '-c', 'raise SystemExit(7)'], check=False).returncode == 7

self_test()
if sys.argv[1:] == ['--self-test']:
    print('known-answer, changed-value, rejected-load, failed-phase, failed-client controls passed')
    raise SystemExit(0)
out = ROOT / sys.argv[1]
out.mkdir(exist_ok=True)
inputs = ROOT / 'inputs'
inputs.mkdir(exist_ok=True)
cases = [
    ('collision', 'json.apple=quince', '{"apple":"pear","berry":"plum"}', 'application/json'),
    ('duplicates', 'json.apple=quince&json.apple=lime', '{"apple":"pear"}', 'application/json'),
    ('query_only', 'json.apple=quince&json.apple=lime', '{}', 'application/json'),
    ('body_only', '', '{"apple":"pear"}', 'application/json'),
    ('miss_query', 'json.apple=', '{"apple":"pear"}', 'application/json'),
    ('miss_body', 'json.apple=quince', '{"apple":""}', 'application/json'),
    ('all_miss', 'json.apple=', '{"apple":""}', 'application/json'),
    ('equal', 'json.apple=pear&json.apple=pear', '{"apple":"pear"}', 'application/json'),
    ('case', 'JSON.Apple=quince&json.apple=lime', '{"apple":"pear"}', 'application/json'),
    ('form', 'json.apple=quince', 'json.apple=pear&json.apple=lime', 'application/x-www-form-urlencoded'),
    ('no_body_parse', 'json.apple=quince&json.apple=lime', '{"apple":"pear"}', 'text/plain'),
    ('absent', 'other=plum', '{}', 'application/json'),
]
variants = [
    ('ordinary', '@rx .+', '', 2),
    ('capture', '@rx (.+)', ',capture', 2),
    ('upper_capture', '@rx (.+)', ',capture,t:uppercase', 2),
    ('one_body', '@streq pear', '', 2),
    ('one_query', '@streq quince', '', 2),
    ('phase1_capture', '@rx (.+)', ',capture', 1),
    ('phase3_capture', '@rx (.+)', ',capture', 3),
    ('phase5_capture', '@rx (.+)', ',capture', 5),
    ('no_actions', '@rx (.+)', ',capture', 2),
]
results = []
raw = {}
for variant, op, extra, phase in variants:
    conf = 'SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_HEADERS:Content-Type "@contains application/json" "id:288101,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON"\n'
    actions = '' if variant == 'no_actions' else ",setvar:'tx.path=%{MATCHED_VAR}',setvar:'tx.hits=+1',setvar:'tx.trace=%{TX.trace}/%{MATCHED_VAR}:%{TX.1}'"
    conf += f'SecRule ARGS:json.apple "{op}" "id:288102,phase:{phase},pass,log,msg:\'hit-%{{MATCHED_VAR}}-%{{TX.1}}\',tag:\'tag-%{{MATCHED_VAR}}-%{{TX.1}}\',logdata:\'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}|%{{TX.path}}|%{{TX.hits}}|%{{TX.trace}}|%{{TX.0}}|%{{TX.1}}\'{extra}{actions}"\n'
    conf += f'SecAction "id:288103,phase:{phase},pass,log,msg:\'later\',logdata:\'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}|%{{TX.path}}|%{{TX.hits}}|%{{TX.trace}}|%{{TX.0}}|%{{TX.1}}\'"\n'
    rule = inputs / (variant + '.conf')
    rule.write_text(conf)
    for name, query, body, ctype in cases:
        bodyfile = inputs / (name + '.body')
        bodyfile.write_text(body)
        label = variant + '--' + name
        args = [str(rule), '/grove' + ('?' + query if query else ''), str(bodyfile), ctype, 'unused']
        result = {'case': label, 'args': args}
        for engine, binary in [('native', '/tmp/t2881-native'), ('rust', 'target/debug/examples/t2881_client')]:
            p = subprocess.run([binary] + args, capture_output=True, text=True)
            raw[label + '.' + engine + '.txt'] = p.stdout
            raw[label + '.' + engine + '.stderr'] = p.stderr
            validate(p, engine)
            result[engine] = rows(p.stdout)
        result['equal'] = result['native'] == result['rust']
        results.append(result)
(out / 'raw.json').write_text(json.dumps(raw, indent=2) + '\n')
(out / 'comparison.json').write_text(json.dumps(results, indent=2) + '\n')
(out / 'summary.txt').write_text(f'{sum(r["equal"] for r in results)}/{len(results)} exact callback/retained row matches\n' + '\n'.join(r['case'] for r in results if not r['equal']) + '\n')
if sys.argv[1] == 'after':
    (ROOT / 'regression.tsv').write_text(''.join(
        '\t'.join([r['case'], pathlib.Path(r['args'][0]).name, r['args'][1], pathlib.Path(r['args'][2]).name, r['args'][3], '\\n'.join(r['native'])]) + '\n'
        for r in results))
print((out / 'summary.txt').read_text())
