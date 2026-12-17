import pathlib,json,re
p=pathlib.Path('/tmp/t2172-pairs'); q=pathlib.Path('/tmp/t2172-targeted-4635')
keys=[pathlib.Path(x).stem for x in (q/'manifest').read_text().splitlines()]
def parse(path,origins=True):
 out={}
 for line in path.read_text().splitlines():
  tag=line.split('\t')[0]
  if tag=='FILE': key=pathlib.Path(line.split('\t')[1]).stem;out[key]=[]
  if tag in {'LOAD','TX','COUNT','MSG','TAG'} or (origins and tag=='ORIGIN'):out[key].append(line)
 return out
rows=[]
for mode in ['file','text']:
 native=parse(p/f'native-{mode}.raw',mode=='file'); rust=parse(q/f'rust-{mode}.raw',mode=='file')
 (q/f'native-{mode}.normalized.json').write_text(json.dumps({k:native[k] for k in keys},indent=2)+'\n')
 (q/f'rust-{mode}.normalized.json').write_text(json.dumps(rust,indent=2)+'\n')
 for k in keys:
  assert 'LOAD\tOK' in rust[k],(mode,k,'load')
  assert native[k]==rust[k],(mode,k,'observed comparison')
  rows.append(dict(mode=mode,case=k,accept=True,ordered_observations_equal=True))
# Separate assertion check: independently derive ordered matching IDs from input declarations.
inputs=json.loads((p/'inputs.json').read_text()); txs=[('OPTIONS','/pear'),('GET','/pear'),('OPTIONS','/pear'),('POST','/pear'),('HEAD','/quince'),('GET','/quince'),('HEAD','/plum'),('HEAD','/quince')]
for mode in ['file','text']:
 records=parse(q/f'rust-{mode}.raw')
 for k,lines in records.items():
  ds=re.findall(r'SecRule REQUEST_(METHOD|URI) "@streq ([^"]+)" "id:(\d+)',inputs[k]); got={};origins={};tx=None
  for line in lines:
   f=line.split('\t')
   if f[0]=='TX':tx=int(f[1])
   if f[0]=='MSG':got.setdefault((tx,int(f[1])),[]).append(f[3])
   if f[0]=='ORIGIN':origins.setdefault((tx,int(f[1])),[]).append(f[3:])
  for i,(method,uri) in enumerate(txs):
   expect=[id for var,val,id in ds if (method if var=='METHOD' else uri)==val]
   assert got.get((i,0),[])==[]
   for phase in range(1,6):assert got.get((i,phase),[])==expect
  # Text origin absence and file origin presence are explicit host observations.
  if mode=='text':assert not origins,(k,'unexpected memory origin')
  else:
   for pos,ids in got.items():assert len(origins.get(pos,[]))==len(ids)
# Literal preserved LF suffix is an observable, not a parser expectation.
for mode in ['file','text']:
 lines=parse(q/f'rust-{mode}.raw')['altered-lf-text']
 assert any(x.endswith('\t6e6563746172696e6533220a706c756d') for x in lines if x.startswith('TAG'))
(q/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
print('PASS: 4 preserved inputs x 2 modes; ordered native equality; independent ordered-ID/phase assertions; file origin presence and memory absence; exact LF tag bytes')
