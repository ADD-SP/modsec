from pathlib import Path
p=Path(__file__).resolve().parent/'inputs'
labels=['EMERGENCY','ALERT','CRITICAL','ERROR','WARNING','NOTICE','INFO','DEBUG']
vals=labels+[s.lower() for s in labels]+['wArNiNg']+[str(i) for i in range(8)]+['8','-1','BANANA']
for j,v in enumerate(vals):
 for kind in ['rule','action','default_rule','default_action','override_rule','override_action','phase2_default_rule','phase2_default_action']:
  phase=2 if kind.startswith('phase2') else 1
  default='default' in kind or 'override' in kind
  action=kind.endswith('action') or kind=='action'
  text='SecRuleEngine On\n'
  if default:text+=f'SecDefaultAction "phase:{phase},pass,log,severity:{v}"\n'
  sev=',severity:NOTICE' if 'override' in kind else ('' if default else f',severity:{v}')
  actions=f'id:229301,phase:{phase},pass,log,msg:apple,logdata:pear{sev}'
  text+= ('SecAction ' if action else 'SecRule REQUEST_METHOD "@streq GET" ')+f'"{actions}"\n'
  # Separate public macro readback, without imposing a projection equivalence assertion.
  text+=f'SecRule REQUEST_METHOD "@streq GET" "id:229302,phase:{phase},pass,log,msg:plum,logdata:%{{RULE.severity}}"\n'
  (p/f'{j:02}_{kind}.conf').write_text(text)
for kind in ['rule','action']:
 text='SecRuleEngine On\n'+('SecAction ' if kind=='action' else 'SecRule REQUEST_METHOD "@streq GET" ')+'"id:229301,phase:1,pass,log,msg:apple,logdata:pear"\n'
 (p/f'control_omitted_{kind}.conf').write_text(text)
