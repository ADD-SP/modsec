"""Reduced fixed ordinary public-API comparison, not a general verifier."""
import json
import re
from pathlib import Path
import sys

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / 'evidence'

def snapshots(path, rust=False):
    result = []
    tx = None
    for line in path.read_text().splitlines():
        if line.startswith('TX '):
            _, index, method = line.split()
            tx = (int(index), method)
        if line.startswith('PHASE '):
            match = re.fullmatch(r'PHASE ([12]) RESULT (\S+) CALLBACKS (\d+)(?: MESSAGES (\d+))? RETAINED (\d+)', line)
            assert match, (path, line)
            phase, outcome, callback, legacy, retained = match.groups()
            assert outcome == ('Continue' if rust else '1'), (path, line)
            result.append((tx, int(phase), int(callback), int(retained), int(legacy) if legacy else None))
    assert len(result) == 6, path
    return result

def records(path, rust=False):
    result = []
    tx = None
    for line in path.read_text().splitlines():
        if line.startswith('TX '):
            tx = line
        if line.startswith(('CALLBACK ', 'RETAIN ')):
            # Only the fixed literal fruit labels in these six inputs are parsed.
            if rust:
                line = line.replace('Some(', '').replace(')', '')
            words = line.split(' ', 3)
            channel, rule = words[:2]
            if channel == 'CALLBACK' or not rust:
                payload = words[3]
            else:
                payload = line.split(' ', 2)[2]
            assert rule == '315210'
            assert payload == '\"ordinary basket\" \"papaya\"', (path, line)
            result.append((tx, channel, rule, payload))
    return result

summary = []
for phase in [1, 2]:
    for case in ['plain', 'noaudit', 'reverse']:
        name = f'p{phase}-{case}'
        default = snapshots(root / f'{name}-default.raw')
        structured = snapshots(root / f'{name}-structured.raw')
        after = snapshots(root / f'after-{name}.raw', True)
        before = snapshots(root / f'before-{name}.raw', True)
        assert default == structured, name
        assert records(root / f'{name}-structured.raw') == records(root / f'after-{name}.raw', True), name
        differences = 0
        for native, old, new in zip(structured, before, after):
            assert native[:4] == new[:4], (name, native, new)
            matched = new[0][1] == 'POST' and new[1] >= phase
            assert new[4] == int(matched), (name, new)
            expected = int(matched and case != 'noaudit')
            assert new[2:4] == (expected, expected), (name, new)
            assert old[0:2] == new[0:2] and old[3:] == new[3:], (name, old, new)
            differences += old[2] != new[2]
        summary.append({'case': name, 'snapshots': len(after), 'before_callback_differences': differences, 'after_callback_and_native_retention_differences': 0, 'legacy_view_unchanged': True})
print(json.dumps(summary, indent=2))
