from pathlib import Path
p=Path('/tmp/t2145-pairs/cases')
for alias in ['colon','dot']:
 s=(p/f'unbound-{alias}.conf').read_text()
 s=s.replace('SecRule REQUEST_METHOD "@streq POST" "id:954004', 'SecRule REQUEST_METHOD "@streq POST" "id:954020,phase:1,pass,nolog,setvar:resource.pulp=pear"\nSecRule REQUEST_METHOD "@streq POST" "id:954004')
 (p/f'seeded-{alias}.conf').write_text(s)
s=(p/'empty-literal.conf').read_text().replace('initcol:resource=%{TX.absent}', 'setvar:tx.key=,initcol:resource=%{TX.key}')
(p/'empty-present.conf').write_text(s)
s=(p/'empty-literal.conf').read_text().replace('initcol:resource=%{TX.absent}', 'initcol:resource=')
(p/'empty-explicit.conf').write_text(s)
# First transaction unbound POST writes, next bound PUT reads distinct namespace,
# third unbound GET re-observes original namespace without writes.
s=(p/'unbound-literal.conf').read_text().replace('SecAction "id:954001', 'SecRule REQUEST_METHOD "@streq PUT" "id:954021,phase:1,pass,nolog,initcol:resource=fruit-box"\nSecAction "id:954001')
(p/'switch.conf').write_text(s)
