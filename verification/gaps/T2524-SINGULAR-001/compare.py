"""Compare public TX values and ordered later log readback, not engine wording."""
import pathlib
import re

root = pathlib.Path(__file__).parent
native = {}
logs = {}
case = transaction = None
phases = 0
for line in (root / 'native.out').read_text().splitlines():
    if line.startswith('CONFIG '):
        case = pathlib.Path(line.split()[1]).stem
        assert int(line.rsplit(' ', 1)[1]) > 0, line
    elif line.startswith('TRANSACTION '):
        transaction = line.split()[1]
        logs[case, transaction] = []
    elif line.startswith('TX '):
        key, value = line[3:].split('=', 1)
        native[case, transaction, 'TX', key] = value
    elif 'LOG ModSecurity:' in line:
        rule = re.search(r'\[id "(\d+)"\]', line).group(1)
        data = re.search(r'\[data "([^"]*)"\]', line).group(1)
        native[case, transaction, 'LOG', rule] = data
        logs[case, transaction].append(rule)
    elif line.startswith('PHASE'):
        assert line in {'PHASE1 1', 'PHASE2 1', 'PHASE5 1'}, line
        phases += 1
    elif line.startswith('INTERVENTION '):
        assert line == 'INTERVENTION 0', line
rust = {}
for line in (root / 'rust-after.out').read_text().splitlines():
    match = re.fullmatch(r'([^ /]+)/(\d+) TX ([^=]+)=(.*)', line)
    if match:
        case, transaction, key, value = match.groups()
        rust[case, transaction, 'TX', key] = value
    match = re.fullmatch(r'([^ /]+)/(\d+) LOG (\d+) (.*)', line)
    if match:
        case, transaction, rule, value = match.groups()
        rust[case, transaction, 'LOG', rule] = value
assert phases == 240, phases
assert len(logs) == 80, len(logs)
assert all(ids == ['252611', '252612', '252615'] for ids in logs.values()), logs
assert len(native) == 480, len(native)
assert native == rust, [(k, v, rust.get(k)) for k, v in native.items() if rust.get(k) != v]
print('PASS: 16 configurations, 80 isolated transactions, 240 TX fields and 240 ordered phase-1/2/5 logdata fields agree.')
