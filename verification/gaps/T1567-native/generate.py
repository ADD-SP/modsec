from pathlib import Path
root=Path(__file__).resolve().parent
cases={
 'interleaved': [('X-Basket','Apple'),('X-Peach','Peach'),('X-Basket','Pear')],
 'interleaved-reverse': [('X-Basket','Pear'),('X-Peach','Peach'),('X-Basket','Apple')],
 'minimum': [('X-Basket','Apple'),('X-Peach','Peach')],
 'unique': [('X-Apple','Apple'),('X-Peach','Peach'),('X-Pear','Pear')],
 'empty': [],
 'one-group': [('X-Basket','Apple'),('X-Basket','Peach'),('X-Basket','Pear')],
 'noncontiguous': [('X-Basket','Apple'),('X-Peach','Peach'),('X-Req','Plum'),('X-Basket','Pear'),('X-Peach','Apricot')],
 'longer': [('X-Apple','Apple'),('X-Peach','Peach'),('X-Req','Pear'),('X-Basket','Plum'),('X-Peach','Apricot'),('X-Apple','Cherry'),('X-Req','Mango'),('X-Basket','Orange')],
 'spelling': [('X-Basket','Apple'),('X-Peach','Peach'),('x-basket','Pear')],
 'empty-value': [('X-Basket',''),('X-Peach','Peach'),('X-Basket','Pear')],
 'fresh-after': [],
}
for key in ['unique','noncontiguous','longer']:
 cases[key+'-reverse']=list(reversed(cases[key]))
(root/'fixtures.tsv').write_text(''.join('CASE\t'+k+'\n'+''.join(n+'\t'+v+'\n' for n,v in h) for k,h in cases.items()))
for side,phase in [('request',1),('response',3)]:
 for transform in ['none','lowercase']:
  var=side.upper()+'_HEADERS'
  data=f"trace=%{{tx.trace}};copied-name=%{{tx.name}};copied-value=%{{tx.value}};retained-name=%{{MATCHED_VAR_NAME}};retained-value=%{{MATCHED_VAR}};replay-name=%{{MATCHED_VARS_NAMES}};replay-value=%{{MATCHED_VARS}};interpolated=%{{{var}}}"
  lines=['SecRuleEngine On','SecAuditEngine Off','SecRequestBodyAccess Off','SecResponseBodyAccess Off',f'SecAction "id:7100,phase:{phase},pass,nolog,setvar:tx.trace=START"',f'SecRule {var} "@rx ^" "id:7101,phase:{phase},pass,log,t:{transform},setvar:\'tx.trace=%{{tx.trace}}|%{{MATCHED_VAR_NAME}}:%{{MATCHED_VAR}}\',setvar:\'tx.name=%{{MATCHED_VAR_NAME}}\',setvar:\'tx.value=%{{MATCHED_VAR}}\',msg:\'matched\',logdata:\'{data}\'"',f'SecAction "id:7102,phase:{phase},pass,log,msg:\'after-match\',logdata:\'{data}\'"',f'SecRule {var} "@streq FruitAbsent" "id:7103,phase:{phase},pass,log,t:{transform},msg:\'unexpected-miss-match\'"',f'SecAction "id:7104,phase:{phase},pass,log,msg:\'after-miss\',logdata:\'{data}\'"']
  (root/f'{side}-{transform}.conf').write_text('\n'.join(lines)+'\n')
