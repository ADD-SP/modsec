import json,sys
from pathlib import Path
root=Path(__file__).resolve().parent
stage=sys.argv[1]
out=root/stage
records={}
for side in ['native','rust']:
 records[side]={}
 for f in sorted(out.glob('*.'+side+'.tsv')):
  name=f.name.split('.')[0]
  lines=f.read_text().splitlines()
  row={'accepted':'LOAD\taccepted' in lines,'snapshots':{},'returns':[]}
  for l in lines:
   fields=l.split('\t')
   if fields[0]=='RETURN':row['returns'].append(fields[1:])
   if fields[0]=='END':row['snapshots'].setdefault('/'.join(fields[1:]),[])
   if fields[0]=='MESSAGE':
    key='/'.join(fields[1:3])
    row['snapshots'].setdefault(key,[]).append({'id':int(fields[3]),'msg':bytes.fromhex(fields[4]).decode(),'data':bytes.fromhex(fields[5]).decode(),'tags':[bytes.fromhex(x).decode() for x in fields[6].split(',') if x]})
  records[side][name]=row
(out/'normalized.json').write_text(json.dumps(records,indent=2)+'\n')
checks=[]
def check(cond,label):
 checks.append(label)
 assert cond,label
equal=0;different=0
for name,native in records['native'].items():
 rust=records['rust'][name]
 if native['accepted'] and rust['accepted']:
  check(native['snapshots'].keys()==rust['snapshots'].keys(),name+' snapshot coverage')
  for k,n in native['snapshots'].items():
   r=rust['snapshots'][k]
   if n==r:equal+=1
   else:different+=1
  check(native['snapshots']==rust['snapshots'],name+' actual ordered messages agree')
for side,configs in records.items():
 for name,row in configs.items():
  rejected=name in ['missing','extra'] or (side=='native' and name=='older-spaces') or (name in ['public-single','altered-single'] and (side=='native' or stage=='after'))
  check(row['accepted']!=rejected,side+' '+name+' observed admission')
  if rejected:continue
  for case in ['added-hit','added-miss','original-hit','both-hit','fresh-miss']:
   selected=name!='selector-case-miss'
   hit=case in ['original-hit','both-hit'] or (case=='added-hit' and selected)
   ids=[87300]+([87302] if hit else [])
   check([m['id'] for m in row['snapshots'][case+'/1']]==ids,side+' '+name+' '+case+' phase1 IDs')
   check([m['id'] for m in row['snapshots'][case+'/2']]==ids+([87303] if hit else []),side+' '+name+' '+case+' phase2 IDs')
   check(row['snapshots'][case+'/1'][0]['msg']=='method-control',side+' GET control')
   if hit:
    count='2' if case=='both-hit' and selected else '1'
    check(row['snapshots'][case+'/2'][-1]['data']==count,side+' '+name+' '+case+' actual later count')
  check(all(x[2]=='1' for x in row['returns']) if side=='native' else all(x[2]=='Ok(Continue)' for x in row['returns']),side+' '+name+' API-specific returns')
summary={'stage':stage,'native_accepted':sum(r['accepted'] for r in records['native'].values()),'rust_accepted':sum(r['accepted'] for r in records['rust'].values()),'common_snapshots_equal':equal,'different':different,'assertions_passed':len(checks)}
(out/'assertions.json').write_text(json.dumps({'summary':summary,'assertions':checks},indent=2)+'\n')
print(json.dumps(summary))
