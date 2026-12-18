"""Supplement only redirect host fields missing from paired.py's diagnostic parser.

The original paired verdicts are never changed. Input is retained raw public API
output, not expected test status. This temporary author evidence reader does not
claim a complete §5.3 or official assertion comparison.
"""
import json
from pathlib import Path
import re
import sys

STAGES = ['request_headers', 'request_body', 'response_headers', 'response_body', 'logging']
def rust_stages(stdout):
    match = re.search(r'accepted=(?:true|false);stages=([^\t\n]*)', stdout)
    if not match:
        raise ValueError('missing accepted stage trace')
    out = {}
    for record in match[1].split('|'):
        name, result = record.split('=', 1)
        if result == 'continue':
            out[name] = (0, '')
        elif (m := re.fullmatch(r'deny\(status=([0-9]+);rule_id=([0-9]+)\)', result)):
            out[name] = (int(m[1]), '')
        elif (m := re.fullmatch(r'redirect\(status=([0-9]+);rule_id=([0-9]+);path_hex=([0-9a-f]*)\)', result)):
            out[name] = (int(m[1]), m[3])
        else:
            raise ValueError('unmapped stage result ' + result)
    assert list(out) == STAGES, out
    return out

def native_stages(stdout):
    out = {}
    for record in stdout.splitlines():
        parts = record.split('\t')
        if parts[0] == 'stage' and parts[1] in STAGES:
            assert parts[2] == '1', parts
            out[parts[1]] = (int(parts[3]), parts[4])
    assert list(out) == STAGES, out
    return out

def self_test():
    zero = 'accepted=true;stages=' + '|'.join(p+'=continue' for p in STAGES)
    assert rust_stages(zero) == {p: (0, '') for p in STAGES}
    redirected = zero.replace('request_headers=continue', 'request_headers=redirect(status=419;rule_id=9;path_hex=2f)')
    assert rust_stages(redirected)['request_headers'] == (419, '2f')
    assert rust_stages(redirected) != rust_stages(zero)
    try:
        rust_stages('accepted=true;stages=request_headers=unmapped')
    except ValueError:
        pass
    else:
        raise AssertionError('unknown result must fail')

if __name__ == '__main__':
    self_test()
    output = []
    for record in map(json.loads, Path(sys.argv[1]).read_text().splitlines()):
        sides = record['sides']
        native = sides['native']['raw']['stdout']
        rust = sides['rust']['raw']['stdout']
        assert 'runtime\t' + 'ModSecurity v3.0.17'.encode().hex() in native
        native_load = next(line for line in native.splitlines() if line.startswith('load\t')).split('\t')
        assert int(native_load[1]) >= 0, record['case_id']
        ns, rs = native_stages(native), rust_stages(rust)
        output.append(dict(case_id=record['case_id'], native=ns, rust=rs, same_host_stages=ns == rs,
            original_comparison=record['comparison']))
    print(json.dumps(dict(author_only=True, compared=len(output),
        mismatches=[r['case_id'] for r in output if not r['same_host_stages']], cases=output), indent=2))
    assert all(r['same_host_stages'] for r in output)
