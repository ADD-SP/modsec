from pathlib import Path
r=Path('verification/appended-args-semantics/inputs')
for fam in ['ARGS','ARGS_GET','ARGS_POST']:
 for kind,orig,add in [('literal',':birch',':basket'),('pattern',':/^birch/',':/^basket/'),('bare','',':/^basket/'),('count','&',':/^basket/')]:
  target='&'+fam if orig=='&' else fam+orig
  for phase in [1,2]:
   text=f'''SecRuleEngine On
SecRequestBodyAccess On
SecAuditEngine Off
SecRule {target} "@rx ." "id:879501,phase:{phase},pass,log,msg:'Birch',logdata:'%{{MATCHED_VAR_NAME}}~%{{MATCHED_VAR}}',setvar:tx.count=+1,setvar:tx.walk='%{{tx.walk}}[%{{MATCHED_VAR_NAME}}~%{{MATCHED_VAR}}]',setvar:tx.last=%{{MATCHED_VAR_NAME}}"
SecRuleUpdateTargetByMsg Birch {fam}{add}
SecAction "id:879502,phase:{phase},pass,log,msg:'readback',logdata:'%{{tx.count}};%{{tx.walk}};%{{tx.last}}'"
'''
   (r/f'{fam}-{kind}-{phase}.conf').write_text(text)
(r/'uris.txt').write_text('/?birch=one&BiRcH=two&basket=three&BaSkEt=four\n/?BiRcH=one&BaSkEt=two\n/?birch=one&basket=two\n/?else=none\n/\n')
