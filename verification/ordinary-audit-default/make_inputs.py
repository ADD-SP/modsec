from pathlib import Path
p=Path(__file__).parent
(p/'inputs/transactions.tsv').write_text('PUT\t/fruit\t1.1\nGET\t/pear\t1.1\nPUT\t/plum\t1.1\n')
cases=[]
for label in ['Peach','Quince']:
 for kind in ['rule','action']:
  for name,defs,phase,local,late in [
   ('absent',[],1,'log',False),
   ('inherited-early-noaudit',[(1,'log,noauditlog')],1,'',False),
   ('inherited-late-noaudit',[(1,'log,noauditlog')],1,'',True),
   ('inherited-early-audit',[(1,'nolog,auditlog')],1,'',False),
   ('inherited-late-audit',[(1,'nolog,auditlog')],1,'',True),
   ('inherited-other-phase',[(2,'log,noauditlog')],1,'',False),
   ('inherited-phase2',[(1,'log,auditlog'),(2,'log,noauditlog')],2,'',False),
   ('local-audit-quiet-default',[(1,'nolog,noauditlog')],1,'auditlog',False),
   ('local-noaudit-default',[(1,'log,auditlog')],1,'noauditlog',False),
   ('early-noaudit',[(1,'log,noauditlog')],1,'log',False),
   ('late-noaudit',[(1,'log,noauditlog')],1,'log',True),
   ('other-phase',[(2,'log,noauditlog')],1,'log',False),
   ('phase2-both',[(1,'log,auditlog'),(2,'log,noauditlog')],2,'log',False),
   ('phase2-reversed',[(2,'log,noauditlog'),(1,'log,auditlog')],2,'log',False),
   ('phase2-late',[(1,'log,auditlog'),(2,'log,noauditlog')],2,'log',True),
   ('local-audit',[(1,'log,noauditlog')],1,'log,auditlog',False),
   ('local-noaudit',[(1,'log,auditlog')],1,'log,noauditlog',False),
   ('quiet-default-audit',[(1,'nolog,auditlog')],1,'nolog',False),
   ('quiet-local-audit',[],1,'nolog,auditlog',False),
   ('quiet-local-noaudit',[],1,'nolog,noauditlog',False),
   ('phase5-noaudit',[(5,'log,noauditlog')],5,'log',False),
  ]:
   ident=223300+len(cases)
   default=''.join(f'SecDefaultAction "phase:{ph},pass,{act}"\n' for ph,act in defs)
   actions=f'id:{ident},phase:{phase},pass,{local + ',' if local else ''}msg:\'{label}\''
   rule=f'SecRule REQUEST_METHOD "@streq PUT" "{actions}"\n' if kind=='rule' else f'SecAction "{actions}"\n'
   text='SecRuleEngine On\nSecAuditEngine Off\nSecAuditLogParts H\n'+(rule+default if late else default+rule)
   filename=f'{label.lower()}-{kind}-{name}.conf'
   (p/'inputs'/filename).write_text(text)
   cases.append(filename)
(p/'inputs/cases.txt').write_text('\n'.join(cases)+'\n')
