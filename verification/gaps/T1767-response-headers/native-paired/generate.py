from pathlib import Path
out=['SecRuleEngine On','SecRequestBodyAccess On','SecResponseBodyAccess Off','SecAuditEngine Off']
for p in (1,2,3):
 n=982000+p*100
 def rule(var,op,msg,extra=''):
  global n
  n+=1
  out.append(f'SecRule {var} "{op}" "id:{n},phase:{p},pass,log,msg:\'{msg}\',logdata:\'value=%{{MATCHED_VAR}};name=%{{MATCHED_VAR_NAME}}\'{extra}"')
 for var,label in [('&RESPONSE_HEADERS','total'),('&RESPONSE_HEADERS:X-Fruit','named'),('&RESPONSE_HEADERS_NAMES','names-total'),('&RESPONSE_HEADERS_NAMES:X-Fruit','names-named')]:
  for i in range(4):rule(var,f'@eq {i}',f'{label}-{i}')
 rule('RESPONSE_HEADERS','@rx .*','values',',multiMatch')
 rule('RESPONSE_HEADERS_NAMES','@rx .*','names',',multiMatch')
 for fruit in ('apple','pear','text/plain',''):
  rule('RESPONSE_HEADERS:X-Fruit',(f'@streq {fruit}' if fruit else '@rx ^$'),f'note-{fruit or "empty"}')
 rule('RESPONSE_HEADERS_NAMES:X-Fruit','@streq X-Fruit','name-note')
 rule('RESPONSE_HEADERS:X-Fruit','@rx .*','copy',f",setvar:'tx.copy{p}=%{{MATCHED_VAR}}'")
 rule(f'TX:copy{p}','@rx .*','read-copy')
 if p>1:
  rule('TX:copy1','@rx .*','old-copy1')
 if p>2:
  rule('TX:copy2','@rx .*','old-copy2')
Path(__file__).with_name('rules.conf').write_text('\n'.join(out)+'\n')
