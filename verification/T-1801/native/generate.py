from pathlib import Path
p=Path(__file__).parent
cases=[]
def add(name,pre,decls): cases.append((name,pre,decls))
for prior in ['missing','apple','empty']:
 for new in ['pear','empty','remove']:
  seed=[] if prior=='missing' else ['setvar:tx.bucket='+('%{REQUEST_HEADERS.X-Empty}' if prior=='empty' else prior)]
  assignment='setvar:!tx.bucket' if new=='remove' else 'setvar:tx.bucket='+('%{REQUEST_HEADERS.X-Empty}' if new=='empty' else new)
  for order in ['assign_bind','bind_assign']:
   actions=[assignment,'initcol:global=%{TX.bucket}'] if order=='assign_bind' else ['initcol:global=%{TX.bucket}',assignment]
   add(f'mixed_{prior}_{new}_{order}',seed,[actions])
   add(f'split_{prior}_{new}_{order}',seed,[[a] for a in actions])
add('repeated_mixed_apple_pear',['setvar:tx.bucket=apple'],[['initcol:global=%{TX.bucket}','setvar:tx.bucket=pear','initcol:global=%{TX.bucket}']])
add('repeated_split_apple_pear',['setvar:tx.bucket=apple'],[['initcol:global=%{TX.bucket}'],['setvar:tx.bucket=pear'],['initcol:global=%{TX.bucket}']])
add('static_apple',[],[['initcol:global=apple']])
add('static_pear',[],[['initcol:global=pear']])
add('static_empty',[],[['initcol:global=%{REQUEST_HEADERS.X-Empty}']])
add('unbound',[],[])
inputs=['fixture\tindex\tmode\tbucket\twrite\tdelete']
for name,seed,decls in cases:
 lines=['SecRuleEngine On','SecRequestBodyAccess Off','SecResponseBodyAccess Off','SecAuditEngine Off', 'SecRule REQUEST_HEADERS:X-Mode "!@streq exercise" "id:1000,phase:1,pass,nolog,skipAfter:END_EXERCISE"']
 ident=1100
 def action(acts):
  global ident
  lines.append(f'SecAction "id:{ident},phase:1,pass,nolog,'+','.join(acts)+'"'); ident+=1
 for a in seed: action([a])
 def obs(label):
  global ident
  lines.append(f'SecAction "id:{ident},phase:1,pass,log,msg:\'{label}\',logdata:\'tx=%{{TX.bucket}};value=%{{GLOBAL.value}};mark=%{{GLOBAL.mark}}\'"'); ident+=1
  for count in [0,1]:
   lines.append(f'SecRule &TX:bucket "@eq {count}" "id:{ident},phase:1,pass,log,msg:\'{label}_tx_count_{count}\'"'); ident+=1
  for count in [0,1]:
   lines.append(f'SecRule &GLOBAL:value "@eq {count}" "id:{ident},phase:1,pass,log,msg:\'{label}_count_{count}\'"'); ident+=1
  for fruit in ['apple','pear','plum','empty','cherry']:
   lines.append(f'SecRule GLOBAL:value "@streq {fruit}" "id:{ident},phase:1,pass,log,msg:\'{label}_value_{fruit}\'"'); ident+=1
 def mutations():
  global ident
  lines.append(f'SecRule REQUEST_HEADERS:X-Write "@rx .+" "id:{ident},phase:1,pass,nolog,setvar:global.value=%{{REQUEST_HEADERS.X-Write}}"'); ident+=1
  lines.append(f'SecRule REQUEST_HEADERS:X-Delete "@streq yes" "id:{ident},phase:1,pass,nolog,setvar:!global.value"'); ident+=1
 obs('seeded')
 for d in decls: action(d)
 obs('exercise_before'); mutations(); obs('exercise_after')
 lines+=['SecMarker END_EXERCISE','SecRule REQUEST_HEADERS:X-Mode "!@streq control" "id:2000,phase:1,pass,nolog,skipAfter:END_CONTROL"']
 ident=2100
 action(['initcol:global=%{REQUEST_HEADERS.X-Bucket}']); obs('control_before'); mutations()
 lines.append(f'SecRule REQUEST_HEADERS:X-Mark "@rx .+" "id:2200,phase:1,pass,nolog,setvar:global.mark=%{{REQUEST_HEADERS.X-Mark}}"')
 obs('control_after'); lines+=['SecMarker END_CONTROL']
 (p/'fixtures'/f'{name}.conf').write_text('\n'.join(lines)+'\n')
 seq=[]
 for fruit in ['apple','pear','plum','empty']:
  seq.append(('control',fruit,'-','-'))
 for fruit in ['apple','pear','plum','empty']:
  seq.append(('control',fruit,fruit,'-'))
 seq.append(('exercise','-','cherry','-'))
 for fruit in ['apple','pear','plum','empty']: seq.append(('control',fruit,'-','-'))
 seq.append(('exercise','-','-','yes'))
 for fruit in ['apple','pear','plum','empty']: seq.append(('control',fruit,'-','-'))
 for i,(mode,bucket,write,delete) in enumerate(seq): inputs.append(f'{name}\t{i}\t{mode}\t{bucket}\t{write}\t{delete}')
(p/'inputs.tsv').write_text('\n'.join(inputs)+'\n')
print(f'{len(cases)} fixtures; {len(inputs)-1} transactions')
