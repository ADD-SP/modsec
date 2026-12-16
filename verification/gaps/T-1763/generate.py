from pathlib import Path
p=Path('/tmp/T-1763-native/fixtures')
tail='''SecAction "id:917420,phase:1,pass,log,msg:'tamarillo',logdata:'%{TX.copy}'"
SecAction "id:917421,phase:3,pass,log,msg:'salak',logdata:'%{TX.copy}'"
SecRule &TX:copy "@eq 1" "id:917422,phase:3,pass,log,msg:'soursop'"
'''
for alias in ['RULE:logdata','RULE.logdata']:
 a='colon' if ':' in alias else 'dot'
 for case,init,label in [('missing','','%{TX.absent}'),('empty','setvar:TX.fruit=%{TX.absent}','%{TX.fruit}'),('present','setvar:TX.fruit=medlar','%{TX.fruit}'),('surround-missing','','salak%{TX.absent}tamarillo'),('surround-present','setvar:TX.fruit=medlar','salak%{TX.fruit}tamarillo'),('ordered','','%{TX.fruit}'),('case-control','setvar:TX.fruit=medlar','%{TX.fruit}')]:
  conf='SecRuleEngine On\n'
  if init: conf+=f'SecRule REQUEST_METHOD "@streq PATCH" "id:917400,phase:1,pass,log,msg:\'apple\',{init}"\n'
  before=',setvar:TX.fruit=pear' if case=='ordered' else ',setvar:TX.before=plum'
  macro=alias if case!='case-control' else alias.replace('logdata','LOGDATA')
  conf+=f'SecRule REQUEST_HEADERS:X-Fruit "@streq kumquat" "id:917419,phase:1,pass,log,msg:\'kumquat\',logdata:\'{label}\'{before},setvar:TX.copy=%{{{macro}}},setvar:TX.after=rambutan"\n'+tail
  (p/f'{case}-{a}.conf').write_text(conf)
 # extra plain method guard controls
 conf='SecRuleEngine On\n'+f'SecRule REQUEST_METHOD "@streq PATCH" "id:917419,phase:1,pass,log,msg:\'kumquat\',logdata:\'%{{TX.absent}}\',setvar:TX.copy=%{{{alias}}}"\n'+tail
 (p/f'method-missing-{a}.conf').write_text(conf)
 # precise public residual: no added actions
 conf='SecRuleEngine On\n'+f'SecRule REQUEST_HEADERS:X-Fruit "@streq kumquat" "id:917419,phase:1,pass,log,msg:\'kumquat\',logdata:\'%{{TX.absent}}\',setvar:TX.copy=%{{{alias}}}"\n'+tail
 (p/f'exact-public-{a}.conf').write_text(conf)
Path('/tmp/T-1763-native/inputs.tsv').write_text('PATCH\tkumquat\nPATCH\tmedlar\nPATCH\t-\nGET\tkumquat\n')
