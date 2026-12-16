from pathlib import Path
import json
base=Path(__file__).resolve().parent
index=[]
def emit(kind,member,selector,state):
    name=f"{kind}-{selector.replace(':','_colon_').replace('.','_dot_')}-{state}"
    lines=['SecRuleEngine On']
    if state in ('present','empty_label'):
        label='quince' if state=='present' else '%{TX.unset_label}'
        lines.append(f'SecAction "id:917210,phase:1,pass,nolog,setvar:TX.label={label}"')
    metadata={'literal':'nectarine','present':'crate-%{TX.label}','missing':'crate-%{TX.label}','empty_label':'crate-%{TX.label}','empty_metadata':'','dynamic_empty':'%{TX.unset_label}','absent':None}[state]
    actions="id:917211,phase:1,pass,log,msg:'source'"
    if member=='msg':
        actions="id:917211,phase:1,pass,log"
    if metadata is not None: actions+=f",{member}:'{metadata}'"
    actions+=",setvar:TX.saved=%{"+selector+"}"
    lines.append(('SecAction ' if kind=='action' else 'SecRule REQUEST_METHOD "@streq PUT" ')+f'"{actions}"')
    lines+= [
      'SecRule &TX:saved "@eq 1" "id:917212,phase:1,pass,log,msg:\'present\'"',
      'SecRule &TX:saved "@eq 1" "id:917213,phase:1,pass,log,msg:\'readback\',logdata:\'stored=[%{TX.saved}]\'"',
      'SecRule TX:saved "@streq nectarine" "id:917214,phase:1,pass,log,msg:\'literal-equal\'"',
      'SecRule TX:saved "@streq crate-quince" "id:917215,phase:1,pass,log,msg:\'template-equal\'"',
      'SecRule TX:saved "@streq crate-" "id:917216,phase:1,pass,log,msg:\'missing-or-empty-template\'"',
      'SecRule &TX:saved "@eq 0" "id:917217,phase:1,pass,log,msg:\'absent\'"',
      'SecRule TX:saved "@streq \\"\\"" "id:917218,phase:1,pass,log,msg:\'empty-equal\'"',
      'SecRule REQUEST_URI "@streq /nectarine" "id:917219,phase:1,pass,log,msg:\'uri-control\'"',
      'SecRule REQUEST_METHOD "@streq PUT" "id:917220,phase:1,pass,log,msg:\'method-control\'"',
    ]
    # Empty is observed directly from host TX and readback. No ambiguous empty operator syntax needed.
    lines=[x for x in lines if '917218' not in x]
    p=base/'fixtures'/f'{name}.conf'
    p.write_text('\n'.join(lines)+'\n')
    index.append(dict(file=p.name,kind=kind,member=member,selector=selector,state=state))
for kind in ('action','rule'):
 for member in ('logdata','msg'):
  for sep in ('.',':'):
   for state in ('literal','present','missing','empty_label','empty_metadata','dynamic_empty','absent'):
    emit(kind,member,'RULE'+sep+member,state)
# Family spelling and member spelling are distinct controls, not blanket folding.
for kind in ('action','rule'):
 for selector in ('rule.logdata','rUlE.logdata','RULE.LOGDATA','rule:logdata','rUlE:logdata','RULE:LOGDATA','rUlE.msg','RULE.MSG'):
  member='msg' if selector.lower().endswith('msg') else 'logdata'
  for state in ('literal','missing'):
   emit(kind,member,selector,state)
for kind in ('action','rule'):
 for sep in ('.',':'):
  selector='RULE'+sep+'msg'
  actions="id:917211,phase:1,pass,log,msg:'nectarine',logdata:'self=[%{"+selector+"}]',setvar:TX.saved=%{"+selector+"}"
  source=('SecAction ' if kind=='action' else 'SecRule REQUEST_METHOD "@streq PUT" ')+f'"{actions}"'
  name=f'{kind}-direct-projection-{ord(sep)}.conf'
  (base/'fixtures'/name).write_text('SecRuleEngine On\n'+source+'\nSecRule &TX:saved "@eq 1" "id:917213,phase:1,pass,log,msg:\'readback\',logdata:\'stored=[%{TX.saved}]\'"\n')
  index.append(dict(file=name,kind=kind,member='msg',selector=selector,state='direct_projection'))
(base/'index.json').write_text(json.dumps(index,indent=2)+'\n')
print(len(index))
