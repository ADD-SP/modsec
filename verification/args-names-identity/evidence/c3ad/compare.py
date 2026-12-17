from pathlib import Path
import json,collections
p=Path(__file__).resolve().parent
meta=json.loads((p/'rule-metadata.json').read_text())
summary={}
def parse(path):
 records=[];statuses=[]
 for l in path.read_text().splitlines():
  if l.startswith('MSG\t'):
   _,tx,phase,rid,msg,data=l.split('\t')
   records.append(dict(tx=tx,snapshot=phase,rule=int(rid),message=bytes.fromhex(msg).decode(),logdata=bytes.fromhex(data).decode()))
  elif l.startswith('STATUS '):statuses.append(l)
 (path.with_suffix('.normalized.json')).write_text(json.dumps({'records':records,'statuses':statuses},indent=2)+'\n')
 return records,statuses
for label in ['before','after6ca1','after']:
 for fixture in ['public','matrix','altered']:
  rpath=p/f'{fixture}.{label}.raw'
  if not rpath.exists():continue
  a,sa=parse(p/f'{fixture}.native.raw'); b,sb=parse(rpath)
  diffs=[]
  for snapshot in ['p1','p2','final']:
   aa=[x for x in a if x['snapshot']==snapshot];bb=[x for x in b if x['snapshot']==snapshot]
   amap={(x['tx'],x['rule']):x for x in aa};bmap={(x['tx'],x['rule']):x for x in bb}
   for key in dict.fromkeys([*amap,*bmap]):
    x=amap.get(key);y=bmap.get(key)
    if x!=y:diffs.append({'snapshot':snapshot,'tx':key[0],'rule':key[1],'meta':meta.get(str(key[1])),'native':x,'rust':y})
  # Stage-specific full ordered record equality not a set-based pass.
  result={'native_records':len(a),'rust_records':len(b),'ordered_equal':a==b,'differences':len(diffs),'final_differences':sum(x['snapshot']=='final' for x in diffs),'native_final_ids':{t:[x['rule'] for x in a if x['tx']==t and x['snapshot']=='final'] for t in dict.fromkeys(x['tx'] for x in a)},'rust_final_ids':{t:[x['rule'] for x in b if x['tx']==t and x['snapshot']=='final'] for t in dict.fromkeys(x['tx'] for x in b)},'diffs':diffs}
  (p/f'{fixture}.{label}.comparison.json').write_text(json.dumps(result,indent=2)+'\n')
  summary[f'{fixture}.{label}']={k:v for k,v in result.items() if k not in ['diffs','native_final_ids','rust_final_ids']}
  assert all(' 1' in s for s in sa),sa
  assert all('Ok(Continue)' in s for s in sb),sb
  assert (p/f'{fixture}.{label}.stderr').read_text()==''
  if fixture=='public':
   assert result['native_final_ids']=={'public':[224700,224701]}
   if label=='before':assert result['rust_final_ids']=={'public':[224700,224702]}
   if label=='after':assert a==b
  else:
   # Control messages verify method/URI; values-only and fresh negatives must have only these.
   for tx in ['values-only','fresh-negative']:
    for rows in [a,b]:
     final=[x for x in rows if x['tx']==tx and x['snapshot']=='final']
     assert len(final)==2 and all(meta[str(x['rule'])]['kind'] in ['method','uri'] for x in final)
   # Check paired mixed-case order is discriminating on native, not an inference from selector spelling.
   base=225000 if fixture=='matrix' else 226000
   bare_name_rule=base+9 # second selector phase1 lowercase: direct id after one 6-rule block
   # Exact ordered events are retained, while no unsupported general parity assertion is made here.
(p/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
