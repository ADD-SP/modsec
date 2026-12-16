from pathlib import Path
p=Path('/tmp/t1778-native/fixtures');p.mkdir(exist_ok=True)
header='SecRuleEngine On\nSecAuditEngine Off\n'
readers='''SecRule REQUEST_HEADERS:X-Fruit "@streq loquat" "id:973310,phase:1,pass,log,msg:'loquat-reader',logdata:'%{TX.copy}'"
SecRule TX:copy "@streq quince" "id:973311,phase:3,pass,log,msg:'quince-reader',logdata:'%{TX.copy}'"
SecRule TX:follow "@streq loquat" "id:973312,phase:3,pass,log,msg:'follow-reader',logdata:'%{TX.follow}'"
SecRule REQUEST_METHOD "@streq PATCH" "id:973390,phase:1,pass,log,msg:'method-quince'"
SecRule REQUEST_URI "@streq /basket" "id:973391,phase:1,pass,log,msg:'uri-quince'"
SecRule REQUEST_METHOD "@streq GET" "id:973392,phase:1,pass,log,msg:'negative-quince'"
'''
for order in ['before','after']:
 for choice in ['log','nolog']:
  for phase in [1,2,3,5]:
   for control in ['inherit','log','nolog','auditlog','noauditlog']:
    for label in ['ordinary','omitted','empty']:
     name=f'default-{order}-{choice}-p{phase}-{control}-{label}.conf'
     default=f'SecDefaultAction "phase:1,pass,{choice}"\n'
     msg={ 'ordinary':",msg:'loquat-source'",'omitted':'','empty':",msg:'%{TX.label}'"}[label]
     ctl='' if control=='inherit' else ','+control
     seed='SecAction "id:973300,phase:1,pass,nolog,logdata:\'quince\',setvar:\'TX.label=%{RULE.logdata}\'"\n'
     action=f'SecAction "id:973301,phase:{phase},pass{ctl}{msg},logdata:\'quince\',setvar:\'TX.copy=quince\',setvar:\'TX.follow=loquat\'"\n'
     (p/name).write_text(header+seed+(default+action if order=='before' else action+default)+readers)
# exact filename named publicly: bytes reconstructed from description, NOT original fixture
src=p/'default-after-nolog-p1-inherit-ordinary.conf'
(p/'default-after-nolog-p1-inherit.conf').write_bytes(src.read_bytes())
for name,text in {
'duplicate-default': 'SecDefaultAction "phase:1,pass,log"\nSecDefaultAction "phase:1,pass,nolog"\n',
'duplicate-id': 'SecAction "id:973301,phase:1,pass,msg:\'loquat\'"\nSecDefaultAction "phase:1,pass,nolog"\nSecAction "id:973301,phase:1,pass,msg:\'quince\'"\n',
'literal-empty': 'SecAction "id:973301,phase:1,pass,msg:\'\'"\nSecDefaultAction "phase:1,pass,nolog"\n',
'unrelated-default': 'SecAction "id:973301,phase:1,pass,msg:\'loquat-source\',logdata:\'quince\',setvar:TX.copy=quince,setvar:TX.follow=loquat"\nSecDefaultAction "phase:2,pass,nolog"\n'+readers,
}.items(): (p/(name+'.conf')).write_text(header+text)
