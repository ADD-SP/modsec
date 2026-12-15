import re
from pathlib import Path
def values(name):
    return re.findall(r'^RULE=9100 MSG=\[read\] DATA=\[colon=([^;]*);dot=\1;lower=\1\]$',Path(name+'.out').read_text(),re.M)
assert values('main') == ['', 'apple', 'apple', '', 'plum', 'plum', '', '', 'apple', 'apple', '', '', '']
assert values('unbound') == ['', 'apple', 'apple', 'plum', 'plum', '', '']
assert values('rebind') == ['', 'apple', '']
assert values('colon_write') == ['', '']
for f in ['uppercase','missing_equals','empty_key','unknown']:
    assert 'LOAD=-1' in Path(f+'.out').read_text()
assert 'RULE=9105' not in Path('main.out').read_text()
print('Public measured value/load regression assertions PASS')
