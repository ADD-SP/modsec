from pathlib import Path
import re
p=Path(__file__).parent
expected={
 'two_value':{1,6,8},'two_name':{1,6,8},'two_literal':{1,6,8},'two_contains':{1,6,8},
 'three_value':{2,7},'three_name':{2,7},'three_literal':{2,7},'three_tx_value':{2,3,7},'three_tx_name':{2,3,7},'minimal':{8}}
count=0
for path in sorted((p/'raw').glob('*.txt')):
 if path.name=='build.txt':continue
 text=path.read_text();assert 'VERSION ModSecurity v3.0.17 (Linux)' in text
 assert re.search(r'LOAD [1-9][0-9]* ERROR ""',text),path
 blocks=re.split(r'(?m)^TX ',text)[1:];assert len(blocks)==8,path
 for b in blocks:
  num=int(b.split()[0]);count+=1
  assert re.findall(r'(?m)^(?:CONNECTION|URI_RESULT|HEADERS_RESULT|BODY_RESULT) (\d+)$',b)==['1']*4,(path,num)
  fresh=next(x for x in b.splitlines() if x.startswith('READ fresh'))
  assert not re.search(r'="(?!<absent>)[^"]+"',fresh),(path,num,fresh)
  head=next(x for x in b.splitlines() if x.startswith('READ headers'))
  body=next(x for x in b.splitlines() if x.startswith('READ body'))
  hit=num in expected.get(path.stem,set())
  assert ('TX:hit="quince"' in head)==hit,(path,num,head)
  assert ('TX:readback="quince"' in body)==(hit and path.stem!='minimal'),(path,num,body)
  assert 'TX:later="<absent>"' in body and 'TX:unexpected="<absent>"' in body,(path,num,body)
  if path.stem not in {'protected_tx','protected_count','minimal'}:
   assert 'TX:observed="plum"' in body,(path,num,body)
   ids=re.findall(r'(?m)^RETAINED_BODY id=(\d+)',b)
   want=['100','190','200'] if hit else ['190']
   if path.stem=='independent' and num in {1,6,8}:want=['100','190']
   assert ids==want,(path,num,ids,want)
print(f'PASS: {count} native transactions across 18 configs; load, calls, fresh state, hit/miss, later readback and ordered retained messages asserted.')
