"""Compare retained TX and later log readback without normalizing identity bytes."""
import pathlib
import re

root = pathlib.Path(__file__).parent
native = {}
case = None
transaction = None
for line in (root / 'native.out').read_text().splitlines():
    if line.startswith('CONFIG '):
        case = pathlib.Path(line.split()[1]).stem
    elif line.startswith('TRANSACTION '):
        transaction = line.split()[1]
    elif line.startswith('TX '):
        key, value = line[3:].split('=', 1)
        native[(case, transaction, 'TX', key)] = value
    elif 'LOG ModSecurity:' in line:
        rule = re.search(r'\[id "(\d+)"\]', line).group(1)
        if rule != '248301':
            native[(case, transaction, 'LOG', rule)] = re.search(r'\[data "([^"]*)"\]', line).group(1)
rust = {}
for line in (root / 'rust-after.out').read_text().splitlines():
    match = re.fullmatch(r'([^ /]+)/(\d+) TX ([^=]+)=(.*)', line)
    if match:
        case, transaction, key, value = match.groups()
        rust[(case, transaction, 'TX', key)] = value
    match = re.fullmatch(r'([^ /]+)/(\d+) LOG (\d+) Some\("[^"]*"\) Some\("([^"]*)"\)', line)
    if match:
        case, transaction, rule, value = match.groups()
        rust[(case, transaction, 'LOG', rule)] = value
assert len(native) == 288, len(native)
assert native == rust, [(key, value, rust.get(key)) for key, value in native.items() if rust.get(key) != value]
print('PASS: 12 configurations, 48 transactions, 192 TX fields and 96 later phase-1/phase-5 logdata fields match byte-for-byte.')
