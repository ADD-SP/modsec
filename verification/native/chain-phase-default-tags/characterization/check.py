import json,re,ast
from pathlib import Path
root=Path(__file__).parent
summary=[]
for f in sorted((root/'fixtures').glob('*.conf')):
 name=f.stem;text=f.read_text();chain_lines=[l for l in text.splitlines() if l.startswith('SecRule ') and 'id:196805' not in l]
 n=len(chain_lines);phase=1 if 'phase:1' in text else 2
 default=next((l for l in text.splitlines() if l.startswith('SecDefaultAction')), '')
 tags=lambda line:re.findall(r"tag:'([^']+)'",line)
 d=tags(default);local=[tags(l) for l in chain_lines]
 want_native=[x for l in reversed(local) for x in d+l]
 want_rust=d+[x for l in reversed(local) for x in l]
 paired={}
 for side,expect in [('native',want_native),('rust',want_rust)]:
  raw=(root/'outputs'/f'{name}.{side}.raw').read_text();stderr=(root/'outputs'/f'{name}.{side}.stderr').read_text()
  assert ('LOAD accepted' in raw if side=='rust' else re.search(r'^LOAD [1-9]',raw,re.M)),name
  snaps={};records={};labels={}
  for line in raw.splitlines():
   if line.startswith('SNAP '):
    _,tx,stage,count=line.split();snaps[(int(tx),stage)]=int(count)
   elif line.startswith('REC '):
    _,tx,stage,id,value=line.split(' ',4);records.setdefault((int(tx),stage),[]).append((int(id),json.loads(value)))
   elif line.startswith('LABEL '):
    _,stage,id,value=line.split(' ',3);labels[(stage,int(id))]=json.loads(value)
   elif side=='rust' and line.startswith('META '):
    # Every retained occurrence's octets agree with its display list, not just count.
    octets=ast.literal_eval(line.split('tag_bytes=Some(',1)[1][:-1]);last=records[(int(tx),stage)][-1][1]
    assert octets==[list(x.encode()) for x in last],(name,side,line,last)
  assert len(snaps)==18,(name,side,len(snaps))
  for tx in range(6):
   successful=tx in ([0,2,3,4] if n==1 else [0,2,4] if n==2 else [0,2])
   expected=[]
   if successful:expected.append((196804,expect))
   if 'id:196805' in text and tx in [0,2,3,4]:expected.append((196805,d+['pear']))
   for stage in ['fresh','headers','body']:
    want=expected if stage=='body' or (stage=='headers' and phase==1) else []
    assert records.get((tx,stage),[])==want,(name,side,tx,stage,records.get((tx,stage)),want)
    assert snaps[(tx,stage)]==len(want)
  if side=='native':
   assert len(re.findall(r'^URI 1$',raw,re.M))==6
   assert len(re.findall(r'^HEADERS 1$',raw,re.M))==6
   assert len(re.findall(r'^BODY 1$',raw,re.M))==6
   log_chain=[]
   for line in stderr.splitlines():
    if '[id "196804"]' in line:log_chain.append(re.findall(r'\[tag "([^"]*)"\]',line))
   assert log_chain==[expect]*([4,3,2][n-1]),(name,log_chain)
  else:
   assert raw.count('HEADERS Ok(Continue)')==6
   assert raw.count('BODY Ok(Continue)')==6
   assert labels[('before',196804)]==expect
   assert labels[('after',196804)]==expect
   if 'id:196805' in text:assert labels[('before',196805)]==labels[('after',196805)]==d+['pear']
  paired[side]=records
 summary.append({'case':name,'members':n,'phase':phase,'native':want_native,'rust_base':want_rust,'equal_tags':want_native==want_rust})
for a,b in [('two-default','two-default-late'),('three-multiple-default','three-multiple-late')]:
 for side in ['native','rust']:
  rec=lambda n:[x for x in (root/'outputs'/f'{n}.{side}.raw').read_text().splitlines() if x.startswith(('SNAP ','REC '))]
  assert rec(a)==rec(b),(a,b,side)
(root/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(f'PASS {len(summary)} paired loads; {len(summary)*6} fresh transactions per side; {len(summary)*18} snapshots per side')
print('PASS exact ID/order/count/tag expectations, phase timing, misses, fresh repeat, late defaults, native fallback-log tags, Rust labels and tag bytes')
print('Baseline tag differences:',sum(not x['equal_tags'] for x in summary),'cases; this assertion suite EXPECTS the documented base discrepancy, not parity')
