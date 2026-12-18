from pathlib import Path
p=Path(__file__).parent
cases={'single':[('herb','leaf.txt','mint')], 'duplicate':[('herb','leaf.txt','mint'),('herb','sprig.txt','basil')], 'mixed':[('herb','leaf.txt','mint'),('seed','seed.txt','pea'),('herb','sprig.txt','basil')], 'case-duplicate':[('herb','leaf.txt','mint'),('HERB','sprig.txt','basil')], 'zero':[('herb','leaf.txt','')], 'text':[('herb',None,'mint')], 'empty':[], 'empty-name':[('','leaf.txt','mint')], 'empty-filename':[('herb','','mint')]}
for label,parts in cases.items():
 body=''
 for name,filename,value in parts:
  body+=f'--garden\r\nContent-Disposition: form-data; name="{name}"'+(f'; filename="{filename}"' if filename is not None else '')+f'\r\n\r\n{value}\r\n'
 (p/(label+'.body')).write_bytes((body+'--garden--\r\n').encode())
for access in ['On','Off']:
 rules=f'SecRuleEngine On\nSecRequestBodyAccess {access}\n'
 for phase in range(1,4):
  rules+=f'''SecAction "id:{phase*100},phase:{phase},pass,log,msg:'snapshot',logdata:'sum=%{{FILES_COMBINED_SIZE}};all=%{{FILES_SIZES}};herb=%{{FILES_SIZES.herb}};seed=%{{FILES_SIZES.seed}};missing=%{{FILES_SIZES.missing}};file=%{{FILES.herb}};name=%{{FILES_NAMES}}'"\n'''
  for j,target in enumerate(['FILES_COMBINED_SIZE','FILES_SIZES','FILES_SIZES:herb']):
   for n in range(4):
    rules+=f'SecRule &{target} "@eq {n}" "id:{phase*100+10+j*10+n},phase:{phase},pass,log,msg:\'count\'"\n'
  for n in [0,3,4,5,9,12]:
   rules+=f'SecRule FILES_SIZES:herb "@eq {n}" "id:{phase*100+60+n},phase:{phase},pass,log,msg:\'size\',logdata:\'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}\'"\n'
 (p/(access+'.rules')).write_text(rules)
 (p/(access+'-baseline.rules')).write_text(''.join(line for line in rules.splitlines(True) if not line.startswith('SecRule &FILES_COMBINED_SIZE')))
