from pathlib import Path
p=Path(__file__).resolve().parent
old=Path('/workspace/verification/gaps/evidence/T1656-exact-current/fixtures')
variants={
 'msg-only':("",'fruit=lychee','metadata'),
 'logdata-only':("",'fruit','label=guava'),
 'msg-logdata':("",'fruit=lychee','label=guava'),
 'simple-msg':('setvar:TX.trace=lychee','fruit=lychee','metadata'),
 'simple-logdata':('setvar:TX.trace=lychee','fruit','label=guava'),
 'simple-both':('setvar:TX.trace=lychee','fruit=lychee','label=guava'),
 'whole-simple':("setvar:'TX.trace=lychee'",'fruit=lychee','label=guava'),
 'rhs-simple':("setvar:TX.trace='lychee'",'fruit=lychee','label=guava'),
 'literal-colon':('setvar:TX.trace=lychee:guava','fruit=lychee','label=guava'),
 'macro-simple':('setvar:TX.trace=%{TX.seed}/%{TX.label}','fruit=lychee','label=guava'),
 'macro-colon':('setvar:TX.trace=%{TX.seed}:%{TX.label}','fruit=lychee','label=guava'),
 'macro-extra':('setvar:TX.trace=%{TX.seed}=%{TX.label}','fruit=lychee','label=guava'),
 'rhs-extra':("setvar:TX.trace='lychee=guava'",'fruit=lychee','label=guava'),
 'literal-extra':('setvar:TX.trace=lychee=guava','fruit=lychee','label=guava'),
 'rhs-original':("setvar:TX.trace='TX.trace=lychee'",'fruit=lychee','label=guava'),
 'matched-colon':('setvar:TX.trace=%{MATCHED_VAR_NAME}:%{MATCHED_VAR}','fruit=lychee','label=guava'),
}
readback='SecAction "id:995200,phase:5,pass,log,msg:\'readback trace=[%{TX.trace}] label=[%{TX.label}] seed=[%{TX.seed}] count=[%{TX.count}] fruit=[%{TX.fruit}]\',logdata:\'trace=[%{TX.trace}]\'"\n'
for i,val in enumerate(['start','lychee','lychee:guava','lychee/guava','guava',':','REQUEST_HEADERS:X-Fruit:lychee']):
 readback+=f'SecRule TX:trace "@streq {val}" "id:{995210+i},phase:5,pass,log,msg:\'readback exact trace {val}\'"\n'
# Shared explicit downstream echoes and equality controls for every executable config.
for typ in ['action','rule']:
 for order in ['first','last']:
  for kind,(assignment,msg,data) in variants.items():
   actions=[f"msg:'{msg}'",f"logdata:'{data}'"]
   if assignment:actions.insert(0,assignment)
   if order=='last':actions.reverse()
   prefix='SecAction' if typ=='action' else 'SecRule REQUEST_HEADERS:X-Fruit "@streq lychee"'
   source='SecRuleEngine On\nSecRequestBodyAccess Off\nSecResponseBodyAccess Off\n'
   source+='SecAction "id:995100,phase:1,pass,log,setvar:TX.seed=lychee,setvar:TX.label=guava,setvar:TX.trace=start,msg:\'seed\'"\n'
   source+=prefix+' "id:995101,phase:1,pass,log,'+','.join(actions)+'"\n'+readback
   (p/'fixtures'/f'S1656-{typ}-{order}-{kind}.conf').write_text(source)
for f in old.glob('original-*.conf'):
 (p/'fixtures'/('S1656-'+f.name)).write_text(f.read_text()+readback)
