import pathlib,json,collections,re
p=pathlib.Path('/tmp/t2172-pairs')
def parse(name,origins=True):
 out={}
 for line in (p/(name+'.raw')).read_text().splitlines():
  tag=line.split('\t')[0]
  if tag=='FILE': key=pathlib.Path(line.split('\t')[1]).stem;out[key]=[]
  if tag in {'LOAD','TX','COUNT','MSG','TAG'} or (origins and tag=='ORIGIN'):out[key].append(line)
 return out
names=['native-file','native-text','rust-file','rust-text']
data={k:parse(k) for k in names}
for k,v in data.items():(p/(k+'.normalized.json')).write_text(json.dumps(v,indent=2)+'\n')
rows=[]
for k in data['native-file']:
 n=data['native-file'][k];r=data['rust-file'][k]
 row=dict(case=k,native_accept='LOAD\tOK' in n,rust_accept='LOAD\tOK' in r,file_equal=n==r,text_equal=parse('native-text',False)[k]==parse('rust-text',False)[k],native_modes_equal=n==data['native-text'][k],rust_modes_equal=parse('rust-file',False)[k]==parse('rust-text',False)[k])
 rows.append(row)
 print(json.dumps(row))
(p/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
def phase1_messages(lines):
 tx=None; out={}
 for line in lines:
  if line.startswith('TX\t'):tx=line.split('\t')[1];out[tx]=[]
  if line.startswith(('MSG\t1\t','TAG\t1\t','ORIGIN\t1\t')):out[tx].append(line)
 return out
with (p/'witnesses.txt').open('w') as f:
 for k in data['native-file']:
  for name in ['native-file','rust-file']:
   f.write(k+' '+name+'\n')
   for tx,msgs in phase1_messages(data[name][k]).items():
    f.write('transaction '+tx+'\n'+'\n'.join(msgs)+'\n')
print('totals',len(rows),'native_accept',sum(x['native_accept'] for x in rows),'rust_accept',sum(x['rust_accept'] for x in rows),'file_equal',sum(x['file_equal'] for x in rows),'text_equal',sum(x['text_equal'] for x in rows))
for name in names:
 lines=(p/(name+'.raw')).read_text().splitlines()
 print(name,'returns',dict(collections.Counter(x for x in lines if x.startswith(('RETURN\t','URI_RETURN\t')))))
inputs=json.loads((p/'inputs.json').read_text())
transactions=[('OPTIONS','/pear'),('GET','/pear'),('OPTIONS','/pear'),('POST','/pear'),('HEAD','/quince'),('GET','/quince'),('HEAD','/plum'),('HEAD','/quince')]
for name in names:
 for key,lines in data[name].items():
  if 'LOAD\tOK' not in lines:continue
  decls=re.findall(r'SecRule REQUEST_(METHOD|URI) "@streq ([^"]+)" "id:(\d+)',inputs[key])
  tx=None
  got={}
  for line in lines:
   fields=line.split('\t')
   if fields[0]=='TX': tx=int(fields[1])
   if fields[0]=='MSG':got.setdefault((tx,int(fields[1])),[]).append(fields[3])
  for tx,(method,uri) in enumerate(transactions):
   expect=[id for var,val,id in decls if (method if var=='METHOD' else uri)==val]
   assert got.get((tx,0),[])==[],(name,key,tx,'phase0')
   for phase in range(1,6):assert got.get((tx,phase),[])==expect,(name,key,tx,phase,expect,got)
print('observed_difference_set', [x['case'] for x in rows if not x['file_equal']])
assert all(x['file_equal']==x['text_equal'] and x['native_modes_equal'] and x['rust_modes_equal'] for x in rows)
for case in ['new-open-significant-text','new-open-significant-comment','new-open-eof-run'] + [x for x in inputs if x.startswith('altered-')]:
 suffix=inputs[case].rsplit("tag:'",1)[1].encode('ascii').hex()
 native=phase1_messages(data['native-file'][case])['4']
 assert [x.split('\t')[-1] for x in native if x.startswith('TAG')][-1]==suffix
print('PASS: every accepted source declaration has exact method/URI enrollment witnesses at all applicable phases; repeat and misses verified; difference set reported and retained open suffix bytes verified')
