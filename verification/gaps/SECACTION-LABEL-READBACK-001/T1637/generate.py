from pathlib import Path
root=Path(__file__).resolve().parent
for kind in ['action','rule']:
 for label,decl in [('literal',",msg:'quince-solid'"),('fruit',",msg:'%{TX:fruit}'"),('empty',",msg:'%{TX:empty}'"),('absent','')]:
  for updates in ['none','before','after','repeat','split','flip-log','flip-nolog']:
   for logging in ['log','nolog']:
    name=f'new-{kind}-{label}-{updates}-{logging}'
    lines=['SecRuleEngine On', 'SecAction "id:91000,phase:1,pass,nolog,setvar:tx.empty=%{RULE:msg},setvar:tx.fruit=quince"']
    if updates in ['before','split']: lines += ['SecRuleUpdateActionById 91001 "msg:\'quince-before\'"']
    head='SecAction ' if kind=='action' else 'SecRule REQUEST_METHOD "@streq PATCH" '
    lines += [head+f'"id:91001,phase:1,pass,{logging}'+decl+",setvar:tx.picked=%{RULE:msg},logdata:'kept=[%{TX:picked}]'\""]
    if updates in ['after','repeat','split','flip-log','flip-nolog']:
     lines += ['SecRuleUpdateActionById 91001 "msg:\'quince-first\'"']
    if updates in ['repeat','split']: lines += ['SecRuleUpdateActionById 91001 "msg:\'quince-last\'"']
    if updates.startswith('flip-'): lines += ['SecRuleUpdateActionById 91001 "msg:\'quince-last\','+updates[5:]+'"']
    lines += ['SecRule &TX:empty "@eq 1" "id:91002,phase:1,pass,log,msg:\'seed-present\'"',
      'SecRule TX:empty "@rx ^$" "id:91003,phase:1,pass,log,msg:\'seed-empty\'"',
      'SecRule &TX:picked "@eq 1" "id:91004,phase:1,pass,log,msg:\'picked-present\',logdata:\'picked=[%{TX:picked}]\'"',
      'SecRule TX:picked "@rx ^$" "id:91005,phase:1,pass,log,msg:\'picked-empty\'"']
    (root/'fixtures'/f'{name}.conf').write_text('\n'.join(lines)+'\n')
