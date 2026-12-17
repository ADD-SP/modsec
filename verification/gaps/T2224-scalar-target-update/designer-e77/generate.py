from pathlib import Path
p=Path(__file__).parent
(p/'fixtures').mkdir(exist_ok=True)
inputs=[('original-only','/fruit?seed=quince&addon=plain'),('added-only','/fruit?seed=plain&addon=quince'),('both','/fruit?seed=quince&addon=quince'),('neither','/fruit?seed=plain&addon=plain'),('multi-hit','/fruit?seed=quince&addon=quince&addon=quince'),('changed-key','/fruit?seed=plain&basket=quince'),('absent','/fruit'),('added-duplicate','/fruit?seed=plain&addon=plain&addon=quince')]
(p/'inputs.tsv').write_text(''.join(n+'\t'+u+'\n' for n,u in inputs))
for name,target,update,mm,label in [
 ('scalar-msg','TX:fruit','Msg',False,'quince-ledger'),('scalar-no-update','TX:fruit','',False,'quince-ledger'),('scalar-changed-label','TX:fruit','Msg',False,'changed-ledger'),('scalar-absent-label','TX:fruit','Msg',False,''),
 ('scalar-msg-multimatch','TX:fruit','Msg',True,'quince-ledger'),('scalar-id','TX:fruit','Id',False,'quince-ledger'),('scalar-tag','TX:fruit','Tag',False,'quince-ledger'),
 ('args-msg','ARGS_GET:basket','Msg',False,'quince-ledger'),('args-id','ARGS_GET:basket','Id',False,'quince-ledger'),('args-tag','ARGS_GET:basket','Tag',False,'quince-ledger'),
 ('scalar-dot-msg','TX.fruit','Msg',False,'quince-ledger'),('scalar-allargs-msg','TX:fruit','MsgAll',False,'quince-ledger'),
 ('scalar-count-msg','TX:fruit','MsgCount',False,'quince-ledger')]:
 s='SecRuleEngine On\nSecAction "id:87100,phase:1,pass,nolog,setvar:tx.fruit=%{ARGS_GET.seed}"\n'
 acts="id:87101,phase:2,pass,log,tag:'orchard-target',ver:'orchard-v1',rev:'7',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}|%{TX.fruit}',setvar:tx.chosen_name=%{MATCHED_VAR_NAME},setvar:tx.chosen_value=%{MATCHED_VAR}"
 if label: acts+=",msg:'"+label+"'"
 if mm: acts+=',multiMatch,t:lowercase,t:uppercase'
 s+=f'SecRule {target} "@contains quince" "{acts}"\n'
 s+='SecRule REQUEST_METHOD "@streq POST" "id:87102,phase:2,pass,log,msg:\'roundtrip\',logdata:\'%{TX.chosen_name}|%{TX.chosen_value}|%{TX.fruit}\'"\n'
 s+='SecRule &ARGS_GET "@ge 0" "id:87103,phase:2,pass,log,msg:\'count-control\',logdata:\'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}\'"\n'
 if update:
  kind=update.replace('All','').replace('Count','')
  key={'Msg':"'quince-ledger'",'Id':'87101','Tag':"'orchard-target'"}[kind]
  added='ARGS:addon' if 'All' in update else '&ARGS_GET:addon' if 'Count' in update else 'ARGS_GET:addon'
  s+=f'SecRuleUpdateTargetBy{kind} {key} "{added}"\n'
 (p/'fixtures'/f'{name}.conf').write_text(s)
