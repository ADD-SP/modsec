from pathlib import Path
p=Path(__file__).parent
for kind,processor,ctype,body,key in [('xml','XML','application/xml','<root><fruit>apple</fruit></root>','xml.root.fruit'),('form','URLENCODED','application/x-www-form-urlencoded','xml.root.fruit=apple','xml.root.fruit'),('json','JSON','application/json','{"root":{"fruit":"apple"}}','json.root.fruit')]:
 for mode in ['On','OnlyArgs']:
  stem=f'{kind}-{mode}'
  (p/(stem+'.body')).write_text(body)
  (p/(stem+'.type')).write_text(ctype)
  rules=f'SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess Off\nSecAuditEngine Off\nSecParseXmlIntoArgs {mode}\nSecAction "id:118500,phase:1,pass,nolog,ctl:requestBodyProcessor={processor}"\n'
  for phase in [2,3,5]:
   obs=[('ARGS','@streq apple','ARGS apple'),('ARGS_NAMES',f'@streq {key}','ARGS_NAMES full path'),('ARGS_POST','@streq apple','ARGS_POST apple'),(f'ARGS:{key}','@streq apple','ARGS full keyed path'),('ARGS:xml.fruit','@streq apple','ARGS short keyed path')]
   for n,(var,op,label) in enumerate(obs):
    rules+=f'SecRule {var} "{op}" "id:{118500+phase*100+n},phase:{phase},pass,log,msg:\'phase{phase} {label}\',logdata:\'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}\'"\n'
   for n,var in enumerate(['ARGS','ARGS_NAMES','ARGS_POST']):
    rules+=f'SecRule &{var} "@ge 0" "id:{118500+phase*100+10+n},phase:{phase},pass,log,msg:\'phase{phase} {var} count\',logdata:\'%{{MATCHED_VAR}}\'"\n'
   rules+=f'SecRule ARGS_COMBINED_SIZE "@ge 0" "id:{118500+phase*100+20},phase:{phase},pass,log,msg:\'phase{phase} byte size\',logdata:\'%{{MATCHED_VAR}}\'"\n'
  (p/(stem+'.conf')).write_text(rules)
