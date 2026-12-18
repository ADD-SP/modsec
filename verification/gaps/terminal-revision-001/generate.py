"""Finite benign local fixtures; not a random compatibility campaign."""
from pathlib import Path
p = Path('/tmp/rev-fixtures')
p.mkdir(exist_ok=True)
for old in p.glob('*.conf'):
    old.unlink()
i = 0
for kind in ['SecRule REQUEST_METHOD "@streq GET"', 'SecAction']:
    for form in ['rev:berry-r9', "rev:'berry-r9'", 'rev:berry-r9,log', "ver:'berry-r9'", 'rev: berry-r9', 'rev:berry-r9  ', 'rev:pear\\', "rev:'pear\\'", 'rev:%{TX.fruit}', 'rev:', "rev:'", 'notAnAction,rev:berry-r9']:
        for end in ['', '\n', '\r\n']:
            (p / f'{i:03}.conf').write_bytes(f'SecRuleEngine On\n{kind} "id:293901,phase:1,pass,log,msg:\'fruit\',{form}"{end}'.encode())
            i += 1
print(f'{i} fixtures')
