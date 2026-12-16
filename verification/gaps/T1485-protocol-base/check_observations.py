"""Validate observed base behavior, including the host-convenience inconsistency.
Not a fixed-engine acceptance test. Does not normalize unequal protocol inputs.
"""
from pathlib import Path
import re
root = Path(__file__).resolve().parent

def cases(name):
    text = (root / name).read_text()
    result = {}
    for part in text.split('CASE ')[1:]:
        key = part.split()[0]
        result[key] = part
    return result

rust = cases('rust.stdout')
native = cases('native.stdout')
for label, version, method in [('numeric11', '1.1', 'GET'), ('numeric10', '1.0', 'GET'), ('isolation_post', '1.1', 'POST'), ('repeat11', '1.1', 'GET')]:
    r, n = rust[label], native[label]
    protocol = f'HTTP/{version}'
    line = f'{method} /labels {protocol}'
    assert f'TX.protocol=Some("{protocol}")' in r
    assert f'TX.protocol={protocol}\n' in n
    assert f'TX.line=Some("{line}")' in r
    assert f'TX.line={line}\n' in n
    assert 'P1=Ok(Continue)' in r and 'P2=Ok(Continue)' in r
    assert 'P1=1' in n and 'P2=1' in n
    messages = lambda x: [s for s in x.splitlines() if s.startswith('RULE=')]
    assert messages(r) == messages(n), label
    assert f'MSG=p2=[{protocol}]' in r
    assert ('RULE=98505' in r) == (method == 'GET')
    assert f'RULE={98502 if version == "1.1" else 98503}' in r
for label, version in [('prefixed11', '1.1'), ('prefixed10', '1.0')]:
    r, n = rust[label], native[label]
    assert f'TX.protocol=Some("HTTP/HTTP/{version}")' in r
    assert f'TX.line=Some("GET /labels HTTP/{version}")' in r
    assert f'RULE={98502 if version == "1.1" else 98503}' in r
    assert f'MSG=p=[HTTP/HTTP/{version}]' in r
    assert f'TX.protocol=HTTP/HTTP/{version}\n' in n
    assert f'TX.line=GET /labels HTTP/HTTP/{version}\n' in n
    assert 'MSG=direct' not in n
assert 'TX.line=Some("GET /explicit HTTP/1.0")' in rust['host_explicit']
assert 'RULE=98504' not in rust['host_explicit']
assert 'MissingVariable("REQUEST_PROTOCOL")' in rust['host_missing']
assert 'PreviousExecutionFailed' in rust['host_missing']
assert 'TX.protocol=None' in rust['host_missing']
assert 'TX.line=None' in rust['host_missing']
print('PASS: 4 numeric paired cases; 2 identical prefixed input characterization cases; 2 Rust host-only controls')
