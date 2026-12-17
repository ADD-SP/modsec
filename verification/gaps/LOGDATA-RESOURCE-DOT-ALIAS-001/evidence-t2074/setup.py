from pathlib import Path
p=Path('/tmp/dot-study'); (p/'fixtures').mkdir(exist_ok=True)
def act(i,phase,extra): return f'SecAction "id:{i},phase:{phase},pass,log,msg:\'orchard-{i}\',tag:orchard,{extra}"\n'
bind=act(907001,1,'initcol:resource=orchard-quince')
write=act(907002,1,'setvar:resource.label=quince')
for name,macro in [('dot','RESOURCE.label'),('colon','RESOURCE:label'),('mixed','rEsOuRcE.LaBeL')]:
 s='SecRuleEngine On\n'+bind+write+act(907003,1,f"logdata:'label=%{{{macro}}}'")
 s+='SecRule RESOURCE:label "@streq quince" "id:907004,phase:1,pass,log,msg:\'later-label\',tag:orchard"\n'
 for ph in range(2,6): s+=act(907003+ph,ph,f"logdata:'label=%{{{macro}}}'")
 (p/'fixtures'/f'{name}.conf').write_text(s)
s='SecRuleEngine On\n'+act(907010,1,"logdata:'unbound=%{RESOURCE.label}'")+bind+act(907011,1,"logdata:'before=%{RESOURCE.label}'")+write
s+=act(907012,1,"setvar:resource.other=fig,setvar:resource.empty=")
s+=act(907013,1,"logdata:'label=%{RESOURCE.label};other=%{RESOURCE.other};empty=%{RESOURCE.empty};missing=%{RESOURCE.missing}'")
s+=act(907014,2,"initcol:resource=orchard-fig")+act(907015,2,"logdata:'new=%{RESOURCE.label}'")
s+=act(907016,3,"setvar:resource.label=pear")+act(907017,3,"logdata:'later=%{RESOURCE.label}'")
(p/'fixtures'/'states.conf').write_text(s)
for name,m in [('dotted','RESOURCE.label.part'),('empty-member','RESOURCE.'),('unknown','FRUIT.label'),('tx','TX.label'),('ip','IP.label'),('builtin','REQUEST_METHOD'),('unstored','RESOURCE.missing'),('malformed','RESOURCE..label')]:
 (p/'fixtures'/f'control-{name}.conf').write_text('SecRuleEngine On\n'+bind+write+act(907020,1,"setvar:tx.label=fig")+act(907021,1,f"logdata:'value=%{{{m}}}'"))
(p/'fixtures'/'same-action.conf').write_text('SecRuleEngine On\n'+act(907030,1,'initcol:resource=orchard-plum,setvar:resource.label=plum')+act(907031,1,"logdata:'value=%{RESOURCE.label};colon=%{RESOURCE:label}'"))
(p/'fixtures'/'count.conf').write_text('SecRuleEngine On\n'+bind+'SecRule &RESOURCE:label "@eq 0" "id:907040,phase:1,pass,log,msg:\'count-zero\'"\n')
(p/'fixtures'/'dynamic.conf').write_text('SecRuleEngine On\n'+act(907041,1,'initcol:resource=%{REQUEST_METHOD}'))
