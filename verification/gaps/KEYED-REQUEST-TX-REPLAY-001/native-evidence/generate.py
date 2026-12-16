from pathlib import Path
p=Path(__file__).parent
cases=[('two', [('X-Pear-Basket','Quince'),('x-PEAR-basket','Plum')]),('two_reverse',[('x-PEAR-basket','Plum'),('X-Pear-Basket','Quince')]),('three',[('X-Pear-Basket','Quince'),('x-PEAR-basket','Plum'),('X-pear-BASKET','Guava')]),('three_reverse',[('X-pear-BASKET','Guava'),('x-PEAR-basket','Plum'),('X-Pear-Basket','Quince')]),('three_mixed',[('x-PEAR-basket','Plum'),('X-pear-BASKET','Guava'),('X-Pear-Basket','Quince')]),('repeat_same',[('X-Pear-Basket','Quince')]*3),('single',[('X-Pear-Basket','Guava')]),('miss',[('X-Melon','Papaya')]),('fresh',[('x-Pear-Basket','Lychee')]),('empty',[('X-Pear-Basket','')])]
p.joinpath('inputs.tsv').write_text(''.join('\t'.join([case]+[x for pair in hs for x in pair])+'\n' for case,hs in cases))
for transform in ['none','lowercase']:
 lines=['SecRuleEngine On','SecRule REQUEST_METHOD "@streq GET" "id:71000,phase:1,pass,log,t:none,msg:\'method\',logdata:\'n=%{MATCHED_VAR_NAME};v=%{MATCHED_VAR}\'"','SecRule REQUEST_METHOD "@streq POST" "id:71001,phase:1,pass,log,t:none,msg:\'negative\'"']
 for lookup,base,stem in [('x-pear-basket',71120,'fruit'),('X-PEAR-BASKET',71220,'upper')]:
  lines += [f'SecAction "id:{base-1},phase:1,pass,nolog,setvar:tx.{stem}hits=0,setvar:tx.{stem}trace=Begin"',f'SecRule REQUEST_HEADERS:{lookup} "@rx ^" "id:{base},phase:1,pass,log,t:none,t:{transform},msg:\'direct\',logdata:\'n=%{{MATCHED_VAR_NAME}};v=%{{MATCHED_VAR}}\',setvar:tx.{stem}n=%{{MATCHED_VAR_NAME}},setvar:tx.{stem}v=%{{MATCHED_VAR}},setvar:tx.{stem}hits=+1,setvar:tx.{stem}trace=%{{tx.{stem}trace}}|%{{MATCHED_VAR_NAME}}:%{{MATCHED_VAR}}"']
  for off,suffix in [(1,'n'),(2,'v'),(3,'hits'),(4,'trace')]:
   lines += [f'SecRule TX:{stem}{suffix} "@rx ^" "id:{base+off},phase:1,pass,log,t:none,msg:\'reader\',logdata:\'n=%{{MATCHED_VAR_NAME}};v=%{{MATCHED_VAR}}\'"']
 lines += ['SecAction "id:71999,phase:1,pass,log,msg:\'complete\'"']
 p.joinpath(transform+'.conf').write_text('\n'.join(lines)+'\n')
