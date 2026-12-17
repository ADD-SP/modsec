import json,re
from pathlib import Path
p=Path('/tmp/fruit2248')
d=json.loads((p/'normalized.json').read_text())
for engine in ['native','rust']:
 for key,v in d[engine].items():
  import ast
  case,mode=ast.literal_eval(key)
  if v['load']!='OK':continue
  source=(p/(case+'.conf')).read_bytes().decode()
  ids=re.findall(r'id:(\d+)',source)
  for tx,(method,uri) in enumerate([('PUT','/apricot'),('GET','/apricot'),('PUT','/date'),('PUT','/apricot')]):
   expected=[]
   if '86241' in ids and method=='PUT':expected.append('86241')
   if uri=='/apricot':expected.append('86242')
   if '86244' in ids and method=='GET':expected.append('86244')
   for stage in ['request_headers','request_body','response_headers','response_body','logging']:
    actual=[m[2] for m in v['messages'] if m[0]==str(tx) and m[1]==stage]
    after=expected
    assert actual==after,(engine,case,mode,tx,stage,actual,after)
for case in (p/'cases.txt').read_text().splitlines():
 a=d['rust'][str((case,'include'))];b=d['rust'][str((case,'memory_include'))]
 assert a==b,(case,'memory Include difference')
print('Known-answer IDs passed for each accepted client/mode, all four independent transactions and five message snapshots; file/memory Include projection equality checked across 22 inputs.')
