from pathlib import Path
p=Path('/tmp/t2557')
rules='SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n'
for phase in (1,2,3,5):
 for i,target in enumerate(('&MULTIPART_NAME','&MULTIPART_NAME:mint','MULTIPART_NAME','MULTIPART_NAME:mint','ARGS_POST_NAMES','ARGS_POST:mint')):
  op='@ge 0' if target.startswith('&') else '@rx .*'
  rules+=f'SecRule {target} "{op}" "id:{255700+phase*10+i},phase:{phase},pass,log,msg:\'p{phase}/{target}=[%{{MATCHED_VAR}}] bare=[%{{MULTIPART_NAME}}] keyed=[%{{MULTIPART_NAME:mint}}]\'"\n'
p.joinpath('rules.conf').write_text(rules)
fields=[('mint','green'),('sage',''),('mint','fresh')]
body=''.join(f'--herbs\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n' for k,v in fields)+'--herbs--\r\n'
p.joinpath('body.txt').write_bytes(body.encode())
