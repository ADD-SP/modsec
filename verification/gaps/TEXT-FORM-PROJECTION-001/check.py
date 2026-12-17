from pathlib import Path
p = Path(__file__).resolve().parent
native = (p / 'native.raw').read_text().splitlines()
rust = (p / 'rust-fixed.raw').read_text().splitlines()
a = [line for line in native if line.startswith(('CASE ', 'MESSAGE '))]
b = [line for line in rust if line.startswith(('CASE ', 'MESSAGE '))]
assert a == b, 'case/message sequence differs'
assert sum(line.startswith('CASE ') for line in a) == 4
assert sum(line.startswith('MESSAGE ') for line in a) == 124
assert native.count('INTERVENTION 0 status=200 disruptive=0') == 4
for line in ['HEADERS 1', 'APPEND 1', 'BODY 1', 'RESPONSE_HEADERS 1']:
    assert native.count(line) == 4
for line in ['HEADERS Ok(Continue)', 'BODY Ok(Continue)', 'RESPONSE_HEADERS Ok(Continue)']:
    assert rust.count(line) == 4
print('PASS: 4 cases, 124 ordered messages; all applicable phase outcomes agree')
