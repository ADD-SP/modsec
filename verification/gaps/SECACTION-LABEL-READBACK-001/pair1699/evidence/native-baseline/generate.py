from pathlib import Path
root=Path(__file__).resolve().parent
(root/'input.txt').write_text('GET /fruit 1.1\n')
manifest=[]
for state in ['absent','empty','apple']:
 for name,template in [('bare','%{tx.label}'),('prefix','pear-%{tx.label}'),('suffix','%{tx.label}-pear'),('repeat','%{tx.label}%{tx.label}'),('mixed','%{tx.label}%{tx.other}'),('literalempty','')]:
  for kind in ['action','match','miss']:
   for update in ['none','constant','bare','wrapped']:
    case=f'{state}-{name}-{kind}-{update}'
    init="setvar:'tx.order=peach'"
    if state!='absent':init+=",setvar:'tx.label="+('apple' if state=='apple' else '%{tx.unset_fruit}')+"'"
    setup=f'SecAction "id:94000,phase:1,pass,log,msg:\'pear-init\',{init}"\n'
    actions=f"id:94001,phase:1,pass,log,msg:'{template}',logdata:'src=%{{RULE:msg}};id=%{{RULE:id}};label=%{{tx.label}}',setvar:'tx.effect=plum',setvar:'tx.meta=%{{RULE:msg}}',setvar:'tx.sourceid=%{{RULE:id}}',setvar:'tx.order=%{{tx.order}}-plum'"
    if kind=='action':source=f'SecAction "{actions}"\n'
    else:source=f'SecRule REQUEST_METHOD "@streq '+('GET' if kind=='match' else 'POST')+f'" "{actions}"\n'
    later='SecAction "id:94002,phase:1,pass,log,msg:\'pear-after\',logdata:\'effect=%{tx.effect};meta=%{tx.meta};id=%{tx.sourceid};order=%{tx.order};label=%{tx.label}\',setvar:\'tx.readback=%{tx.effect}|%{tx.meta}|%{tx.sourceid}|%{tx.order}\'"\n'
    updates={'constant':'banana','bare':'%{tx.label}','wrapped':'banana-%{tx.label}'}
    tail=f'SecRuleUpdateActionById 94001 "msg:\'{updates[update]}\'"\n' if update!='none' else ''
    config='SecRuleEngine On\nSecRequestBodyAccess Off\nSecAuditEngine Off\n'+setup+source+later+tail
    (root/'fixtures'/f'{case}.conf').write_text(config)
    manifest.append(case)
(root/'cases.txt').write_text('\n'.join(manifest)+'\n')
