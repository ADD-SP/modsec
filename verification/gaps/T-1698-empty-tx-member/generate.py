from pathlib import Path
p=Path(__file__).parent/'fixtures'
(p/'transactions.txt').write_text('GET /fruit 1.1\nPOST /fruit 1.1\nGET /fruit 1.1\n')
base='SecRuleEngine On\nSecAction "id:9101,phase:1,pass,log,msg:\'pear-before\',logdata:\'pear-count\'"\n'
tail='''SecAction "id:9104,phase:1,pass,log,msg:'plum-after',logdata:'pear-count;fruit=%{TX.fruit};seed=%{TX.seed}'"
SecRule &TX "@eq 0" "id:9109,phase:1,pass,log,msg:'peach-count-zero',logdata:'pear-count'"
SecRule &TX "@eq 2" "id:9105,phase:1,pass,log,msg:'peach-count-two',logdata:'pear-count'"
SecRule &TX "@eq 1" "id:9106,phase:1,pass,log,msg:'peach-count-one',logdata:'pear-count'"
SecRule TX "@streq apple" "id:9107,phase:1,pass,log,msg:'apple-value-visible',logdata:'pear-count'"
SecRule TX:fruit "@streq apple" "id:9108,phase:1,pass,log,msg:'apple-named-visible',logdata:'fruit=%{TX.fruit}'"
'''
for kind in ['action','conditional']:
 for member in ['', 'fruit']:
  action=f'id:9103,phase:1,pass,log,msg:\'apple-assignment\',logdata:\'apple-data\',setvar:tx.{member}=apple'
  target=f'SecAction "{action}"\n' if kind=='action' else f'SecRule REQUEST_METHOD "@streq POST" "{action}"\n'
  (p/f'{kind}-{"empty" if not member else "named"}.conf').write_text(base+'SecAction "id:9102,phase:1,pass,nolog,setvar:tx.seed=pear"\n'+target+tail)
(p/'action-no-assignment.conf').write_text(base+'SecAction "id:9102,phase:1,pass,nolog,setvar:tx.seed=pear"\nSecAction "id:9103,phase:1,pass,log,msg:\'apple-control\',logdata:\'apple-data\'"\n'+tail)
(p/'minimal-empty.conf').write_text(base+'SecAction "id:9103,phase:1,pass,log,msg:\'apple-assignment\',logdata:\'apple-data\',setvar:tx.=apple"\n'+tail)
