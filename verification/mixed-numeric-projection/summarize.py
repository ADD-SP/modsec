"""Normalize only known deterministic metadata, keeping raw output alongside."""
import json
import pathlib
import re
import sys
root = pathlib.Path(sys.argv[1])
full = any('retained=' in p.read_text() for p in (root / 'rust').glob('*.raw'))
severity_names = ['Emergency', 'Alert', 'Critical', 'Error', 'Warning', 'Notice', 'Info', 'Debug']
def observation(path, native):
    text = path.read_text()
    load = int(re.search(r'^load=(-?\d+)', text, re.M)[1])
    result = {'load': load, 'records': []}
    if load < 0:
        return result
    method = None
    index = -1
    for line in text.splitlines():
        if line.startswith('method='):
            method = re.search(r'method=(\w+)', line)[1]
            index += 1
        if not native and line.startswith('retained='):
            def optional(name):
                value = re.search(name + r': (None|Some\(".*?"\))', line)[1]
                return '' if value == 'None' else json.loads(value[5:-1])
            severity = re.search(r'severity: (None|Some\((.*?)\))', line)
            value = severity[2] if severity[1] != 'None' else 'Emergency'
            level = severity_names.index(value) if value in severity_names else int(value[8:-1])
            result.setdefault('metadata', []).append([
                json.loads(re.search(r'tags: (\[.*?\])', line)[1]),
                optional('revision'), optional('version'), level])
        if native and 'log=ModSecurity:' in line:
            fields = dict(re.findall(r'\[(id|msg|data|accuracy|maturity) "([^"]*)"\]', line))
            result['records'].append([index, method, int(fields['id']), fields['msg'], fields['data'], int(fields['accuracy']), int(fields['maturity'])])
            if full:
                metadata = dict(re.findall(r'\[(rev|ver|severity) "([^"]*)"\]', line))
                result.setdefault('metadata', []).append([
                    re.findall(r'\[tag "([^"]*)"\]', line), metadata['rev'], metadata['ver'], int(metadata['severity'])])
        elif not native and line.startswith('record='):
            m = re.fullmatch(r'record=(\d+) msg=(None|Some\(".*?"\)) data=(None|Some\(".*?"\)) accuracy=Some\((-?\d+)\) maturity=Some\((-?\d+)\)', line)
            if not m:
                raise ValueError(line)
            def string(value):
                return '' if value == 'None' else json.loads(value[5:-1])
            result['records'].append([index, method, int(m[1]), string(m[2]), string(m[3]), int(m[4]), int(m[5])])
    return result
report = []
for path in sorted((root / 'native').glob('*.raw')):
    n = observation(path, True)
    r = observation(root / 'rust' / path.name, False)
    report.append({'case': path.stem, 'native': n, 'rust': r, 'agree': n == r})
(root / 'normalized.json').write_text(json.dumps(report, indent=2) + '\n')
summary = {'cases': len(report), 'agree': sum(row['agree'] for row in report), 'differences': [row['case'] for row in report if not row['agree']], 'native_accepted': sum(row['native']['load'] >= 0 for row in report)}
(root / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps(summary, indent=2))
