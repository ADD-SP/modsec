"""Local inert request-input controls using existing public API clients."""
import json
import pathlib
import subprocess
import sys
import shlex

root = pathlib.Path(__file__).resolve().parent
repo = root.parents[3]
sys.path.insert(0, str(repo / 'verification/reference-regression'))
from run_rust_batch import frame


def run(args, name, data=None):
    result = subprocess.run(args, cwd=repo, input=data, text=True, capture_output=True, check=True)
    (root / name).write_text(result.stdout)
    (root / (name + '.stderr')).write_text(result.stderr)
    return result.stdout


flags = subprocess.check_output(['pkg-config', '--cflags', '--libs', 'modsecurity'], text=True)
for name, client in [('original', repo / 'verification/gaps/evidence/T2785/native.cpp'), ('reuse', root / 'reuse.cpp')]:
    run(['g++', '-std=c++17', '-Wall', '-Wextra', '-Werror', str(client), '-o', '/tmp/t2821-' + name] + shlex.split(flags), 'build-' + name + '.log')
for case, status, message in [('hit', '418', '1:28001:1:70616972656420626c6f636b::'), ('miss', '0', '1:28002:0:6166746572::')]:
    output = run(['/tmp/t2821-original'], case + '.current.native', (root / ('original/' + case + '.frame')).read_text())
    assert 'stage\trequest_headers\t1\t' + status + '\t' in output
    assert 'message\t' + message in output
reuse = run(['/tmp/t2821-reuse', str(root / 'original/hit.conf')], 'reuse.native')
assert reuse.count('request_headers returned=1 active=1 status=418') == 2
assert reuse.count('request_headers returned=1 active=0 status=0') == 2
source = (root / 'original/hit.conf').read_text()
assert source == (root / 'original/miss.conf').read_text()
# The original Rust command did not consume either native transaction frame.
legacy = run(['cargo', 'run', '-q', '-p', 'modsec', '--example', 'action_flow_probe', '--locked', '--', str(root / 'original/hit.conf'), str(root / 'original/miss.conf')], 'default-get.rust')
assert legacy.count('request\t"GET"\t"/path1?key=value"') == 2
assert legacy.count('message\t1:28002:Some("after"):None') == 2
assert 'Deny' not in legacy
for method in ('POST', 'GET'):
    output = run(['cargo', 'run', '-q', '-p', 'modsec', '--example', 'action_flow_probe', '--locked', '--', '--method', method, '--uri', '/ordinary', str(root / 'original/hit.conf')], method + '.rust')
    assert f'request\t"{method}"\t"/ordinary"' in output
    assert ('Deny { status: 418, rule_id: 28001 }' in output) == (method == 'POST')
    assert ('28002:Some("after")' in output) == (method == 'GET')

cases = []
for method in ('POST', 'GET'):
    cases.append({'rules': source.splitlines(), 'request': {'method': method, 'uri': '/ordinary', 'http_version': '1.1', 'headers': [], 'body': []}, 'client': {'ip': '127.0.0.1', 'port': 12345}, 'server': {'ip': '127.0.0.1', 'port': 80}, 'response': {'status': 200, 'protocol': 'HTTP/1.1', 'headers': [], 'body': []}})
(root / 'cases.json').write_text(json.dumps(cases, indent=2) + '\n')
framed = ''.join(frame(c) + '\n' for c in cases)
(root / 'rust.frames').write_text(framed)
output = run(['cargo', 'run', '-q', '-p', 'modsec-reference-regression-replay', '--locked', '--', '--debug-observations'], 'framed.rust', framed)
rows = output.splitlines()
assert len(rows) == 2
assert 'request_headers=deny(status=418;rule_id=28001)' in rows[0]
assert 'request_headers=continue' in rows[1]
for row, rule_id in zip(rows, (28001, 28002)):
    debug = bytes.fromhex(row.split('\t')[2]).decode()
    assert f'message_retained:phase:1:rule:{rule_id}:' in debug
# A wrong-method projection and missing frame must not look like the positive.
assert 'request_headers=deny(status=418;rule_id=28001)' not in rows[1]
error = run(['cargo', 'run', '-q', '-p', 'modsec-reference-regression-replay', '--locked', '--', '--debug-observations'], 'malformed-frame.rust', '0\t\n')
assert error.startswith('frame_error\t')
print('PASS: default-input fault reproduced; explicit POST/GET and framed positive/negative controls passed')
