#!/usr/bin/env python3
"""Three screened synthetic local geo/count comparisons, not an arbitrary runner."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'modsecurity-regression'))
import adapt
import paired
import execute

out = Path(sys.argv[1]).resolve()
out.mkdir()
rust, native = map(lambda s: Path(s).resolve(), sys.argv[2:4])
cases = []
def case(title, rules):
    return dict(enabled=1, title=title, rules=['SecRuleEngine On']+rules,
                request=dict(method='GET',uri='/count',headers=[['Host','localhost']],body=['']),
                response=dict(headers=[['Content-Type','text/plain']],body=['']),expected=dict(http_code=200))
# Combined legal count/geo callers use only the local synthetic MMDB fixture.
fixture = Path(__file__).resolve().parents[2] / 'crates/modsec/tests/fixtures/geo-city.mmdb'
for configured, seeded in [(True, True), (True, False), (False, False)]:
    rules = ([f'SecGeoLookupDb {fixture}'] if configured else []) + [
        'SecAction "id:291810,phase:1,pass,nolog,setvar:IP.fruit=pear"',
        'SecRule REQUEST_METHOD "@geoLookup" "id:291811,phase:1,pass,nolog"',
        'SecRule &IP:fruit "@geoLookup" "id:291812,phase:1,deny,status:410"',
        'SecRule &IP:missing "@geoLookup" "id:291813,phase:1,deny,status:411"',
        'SecRule &IP "!@geoLookup" "id:291814,phase:1,pass,log,logdata:count-miss"',
        'SecRule GEO:CITY "@streq Recife" "id:291815,phase:2,pass,log,msg:retained"']
    item = case(f'geo-count-configured-{configured}-seeded-{seeded}', rules)
    item['request']['method'] = '200.249.12.31' if seeded else 'GET'
    cases.append(item)

(out/'inputs.json').write_text(json.dumps(cases, indent=2)+'\n')
results = []
for record in adapt.extract(out/'inputs.json'):
    prepared = execute.prepared_case(record)
    frames = dict(native=paired.native_frame(prepared, record['source']),
                  rust=execute.bridge.frame(prepared)+'\n')
    result = dict(title=record['metadata']['title'], frames=frames, sides={})
    for side, command in [('native', [str(native)]), ('rust', [str(rust), '--regression-observation-contract'])]:
        with tempfile.TemporaryDirectory(prefix='ip-count-geo-') as cwd:
            child = subprocess.run(command, input=frames[side], text=True, capture_output=True,
                                   timeout=30, cwd=cwd, env={'PATH':'/usr/bin:/bin', 'TZ':'UTC'})
        result['sides'][side] = dict(command=command, returncode=child.returncode,
                                    stdout=child.stdout, stderr=child.stderr)
    results.append(result)
(out/'raw.json').write_text(json.dumps(results, indent=2)+'\n')
# Fail closed on a process/load fault or missing known-answer observation.
for result in results:
    expected = ['1:291814::636f756e742d6d697373:']
    if result['title'].endswith('seeded-True'):
        expected.append('2:291815:72657461696e6564::')
    for side, child in result['sides'].items():
        assert child['returncode'] == 0, (result['title'], side, child)
        if side == 'native':
            actual = paired.native_observation(child['stdout'])
            assert actual['kind'] == 'execution', actual
            messages = actual['messages']
            assert all(stage['status'] == 0 for stage in actual['stages']), actual
        else:
            fields = child['stdout'].strip().split('\t')
            assert len(fields) == 5 and fields[0] == 'observed', fields
            messages = bytes.fromhex(fields[3]).decode().splitlines()
            actual = execute.bridge.parse_observation(fields[1])
            assert all(stage.get('result') == 'continue' for stage in actual['stages']), actual
        assert messages == expected, (result['title'], side, messages, expected)
    print(result['title'], 'PASS known-answer messages and phase non-intervention')
