from pathlib import Path
root=Path(__file__).parent
expected={
'01-absent-update':['89440|quince-late|'],
'02-declared-copy':['89441|quince-solid|kept=[]','89442|picked-present|picked=[]','89443|picked-empty|'],
'03-present-empty':[],
'04-absent':['89501|picked-present|picked=[]','89502|picked-empty|'],
'06-declared-updates':['89500|quince-solid|kept=[]','89501|picked-present|picked=[]','89502|picked-empty|'],
'07-declared-updates-nolog':['89501|picked-present|picked=[]','89502|picked-empty|'],
'08-absent-updates':['89500|quince-last|kept=[]','89501|picked-present|picked=[]','89502|picked-empty|'],
'10-declared-nolog':['89501|picked-present|picked=[]','89502|picked-empty|'],
'11-empty-witness':['89445|seed-present|','89446|seed-empty|','89447|fruit-control|'],
'12-rule-control':['89600|quince-solid|kept=[quince-solid]','89601|picked-present|picked=[quince-solid]'],
}
for mode,label in [('absent','quince-last'),('literal','quince-gold'),('fruit','quince'),('present-empty',None)]:
 for log in ['log','nolog']:
  events=[] if log=='nolog' or label is None else [f'89801|{label}|kept=[]']
  expected[f'14-{mode}-{log}']=events+['89802|seed-present|','89803|seed-empty|','89804|picked-present|picked=[]','89805|picked-empty|']
for consumer in ['raw','file']:
 for path in sorted((root/'raw').glob(f'*.{consumer}.txt')):
  name=path.name.removesuffix(f'.{consumer}.txt')
  lines=path.read_text().splitlines()
  assert lines[0]=='version=ModSecurity v3.0.17 (Linux)',path
  if name in ['05-explicit-empty','09-empty-updates','13-invalid-phase']:
   assert lines[1]=='load_raw=-1' and lines[2].startswith('error=Rules error.'),path
   assert not any(x.startswith('tx=') for x in lines),path
   continue
  blocks=[]
  for line in lines[2:]:
   if line.startswith('tx='):
    assert line.endswith('connection_raw=1 uri_raw=1 phase1_raw=1'),path
    blocks.append([])
   elif line.startswith('events='):
    assert int(line[7:])==len(blocks[-1]),path
   else: blocks[-1].append(line)
  assert len(blocks)==4,path
  for i,block in enumerate(blocks):
   target=expected[name] if name!='15-method-control' else (['89900|quince-method|'] if i==2 else [])
   assert block==target,(path,i,block,target)
print('PASS: 22 configurations x 2 native loader consumers; 3 rejected/configuration set; 152 phase-1 transactions; exact ordered message/data assertions; GET/POST/PATCH/GET control')
