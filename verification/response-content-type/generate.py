from pathlib import Path
p=Path(__file__).parent/'fixtures'
headers={'absent':[], 'empty':[''], 'pear':['text/pear'], 'plum':['text/plum'], 'repeat':['text/pear','text/pear'], 'mixed':['text/pear','text/plum'], 'reverse':['text/plum','text/pear'], 'last_empty':['text/pear',''], 'first_empty':['','text/pear'], 'param':['text/pear; charset=fruit'], 'leading':[' text/pear; charset=fruit'], 'trailing':['text/pear ; charset=fruit'], 'paramonly':['; fruit=pear'], 'literal':['Content-Type'], 'blank':[' ']}
for k,vs in headers.items(): (p/(k+'.headers')).write_text(''.join(('cOnTeNt-TyPe' if i%2 else 'Content-Type')+'\t'+v+'\n' for i,v in enumerate(vs)))
manifest=[]
for mode in ['count','numeric','text','scalar','invalid']:
 s='SecRuleEngine On\nSecRequestBodyAccess Off\nSecResponseBodyAccess Off\n'
 target={'count':'&RESPONSE_CONTENT_TYPE','numeric':'&RESPONSE_CONTENT_TYPE','text':'&RESPONSE_CONTENT_TYPE','scalar':'RESPONSE_CONTENT_TYPE','invalid':'&RESPONSE_CONTENT_TYPE:fruit'}[mode]
 for phase in [1,3,5]:
  ops=['@eq 0','@eq 1','@eq 2','@streq 0','@streq 1','@streq 2','@contains 1','@contains pear'] if mode!='scalar' else ['@streq text/pear','@streq text/plum','@streq Content-Type','@streq text/pear ','@contains pear','@rx ^$']
  for i,op in enumerate(ops):
   if mode=='numeric' and i>2: continue
   if mode=='text' and i<3: continue
   rid=860000+phase*100+i
   s+=f'SecRule {target} "{op}" "id:{rid},phase:{phase},pass,log,msg:\'hit-{rid}\',setvar:TX.marker{rid}=pear,setvar:TX.value{rid}=%{{MATCHED_VAR}}"\n'
   s+=f'SecRule TX:marker{rid} "@streq pear" "id:{rid+20},phase:{phase},pass,log,msg:\'witness-{rid}\'"\n'
   s+=f'SecRule TX:marker{rid} "@streq pear" "id:{rid+40},phase:5,pass,log,msg:\'retained-{rid}\'"\n'
   s+=f'SecRule TX:value{rid} "@streq 1" "id:{rid+60},phase:5,pass,log,msg:\'retained-count-one-{rid}\'"\n'
 s+='SecRule REQUEST_METHOD "@streq GET" "id:869999,phase:5,pass,log,msg:\'later-label-pear\'"\n'
 (p/(mode+'.rules')).write_text(s)
 for k in headers: manifest.append(f'{mode}-{k}\t{mode}.rules\t{k}.headers\n')
(p/'manifest.tsv').write_text(''.join(manifest))
# Isolated controls prevent a later unsupported comparator masking suffix admission.
with (p/'manifest.tsv').open('a') as m:
 for name,op in [('invalid_eq_zero','@eq 0'),('invalid_eq_one','@eq 1'),('invalid_streq_one','@streq 1')]:
  (p/(name+'.rules')).write_text('SecRuleEngine On\nSecRequestBodyAccess Off\nSecResponseBodyAccess Off\nSecRule &RESPONSE_CONTENT_TYPE:fruit "'+op+'" "id:869901,phase:1,pass,log,msg:\'suffix-fruit\'"\nSecRule REQUEST_METHOD "@streq GET" "id:869902,phase:5,pass,log,msg:\'later-label-plum\'"\n')
  m.write(name+'\t'+name+'.rules\tabsent.headers\n')
