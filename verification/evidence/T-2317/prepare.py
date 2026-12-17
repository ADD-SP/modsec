from pathlib import Path
import hashlib,json
root=Path(__file__).resolve().parent
comment=(root/'public-comment-7803124142.md').read_text()
exact=comment.split('```apache\n',1)[1].split('```',1)[0]
(root/'inputs/public-patch.conf').write_text(exact)
assert (root/'inputs/public-patch.conf').read_text()==exact
(root/'public-extraction.json').write_text(json.dumps({'comment':7803124142,'block':1,'sha256':hashlib.sha256(exact.encode()).hexdigest(),'note':'Exact fenced block including final newline. Historical file bytes and all unspecified host configuration are unavailable; replay choices recorded.'},indent=2)+'\n')
(root/'inputs/public-patch-zero.conf').write_text(exact.replace("plum=%{HIGHEST_SEVERITY}'\"", "plum=%{HIGHEST_SEVERITY}',severity:0\""))
values=[('omitted',None)]+[(str(i),str(i)) for i in range(9)]+[(('mixed-warning' if x=='wArNiNg' else x.lower()),x) for x in ['EMERGENCY','ALERT','CRITICAL','ERROR','WARNING','NOTICE','INFO','DEBUG','wArNiNg']]
for kind in ['rule','action']:
 for name,value in values:
  actions="id:731701,phase:1,pass,log,msg:apricot,logdata:'pear=%{RULE.severity};plum=%{HIGHEST_SEVERITY}'"+((',severity:'+value) if value is not None else '')
  line=('SecRule REQUEST_METHOD "@streq PATCH" ' if kind=='rule' else 'SecAction ')+ '"'+actions+'"\n'
  follow='SecAction "id:731709,phase:1,pass,log,msg:plum,logdata:\'pear=%{RULE.severity};plum=%{HIGHEST_SEVERITY}\'"\n'
  (root/f'inputs/{kind}-{name}.conf').write_text('SecRuleEngine On\n'+line+follow)
for kind in ['rule','action']:
 for phase in [1,2]:
  for override in [False,True]:
   actions=f"id:731801,phase:{phase},pass,log,msg:peach,logdata:'pear=%{{RULE.severity}};plum=%{{HIGHEST_SEVERITY}}'"+(',severity:2' if override else '')
   line=('SecRule REQUEST_METHOD "@streq PATCH" ' if kind=='rule' else 'SecAction ')+ '"'+actions+'"\n'
   (root/f'inputs/default-{kind}-{phase}-{override}.conf').write_text(f'SecRuleEngine On\nSecDefaultAction "phase:{phase},pass,log,severity:5"\n'+line)
for name in ['26_rule.conf','26_action.conf']:
 src=Path('/workspace/verification/evidence/T-2293/inputs')/name
 (root/'inputs'/name).write_bytes(src.read_bytes())
(root/'inputs.sha256').write_text(''.join(f'{hashlib.sha256(p.read_bytes()).hexdigest()}  inputs/{p.name}\n' for p in sorted((root/'inputs').glob('*.conf'))))
