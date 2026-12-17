from pathlib import Path
import json,sys
p=Path(sys.argv[1]); out=Path(sys.argv[2]) if len(sys.argv)>2 else p

def parse(name):
 records={}; case=None; tx=None
 for line in (p/name).read_text().splitlines():
  f=line.split('\t')
  if f[0]=='CASE':
   case=f[1]; records[case]={'load':None,'transactions':{}}
  elif f[0]=='LOAD': records[case]['load']=f[1]
  elif f[0]=='TX':
   tx=f[1]; records[case]['transactions'][tx]={'name':f[2],'messages':[],'returns':[],'readbacks':[]}
  elif f[0] in ('MESSAGE','RETURN','READBACK'):
   key={'MESSAGE':'messages','RETURN':'returns','READBACK':'readbacks'}[f[0]]
   records[case]['transactions'][tx][key].append(f[1:])
 return records
r={s:parse(s+'.raw') for s in ['before-native','before-rust','after-native','after-rust']}
lines=[]
for case,a in r['after-native'].items():
 b=r['after-rust'][case]; pre=r['before-rust'][case]
 lines.append(f'{case}: before Rust={pre["load"]}; after native={a["load"]}, Rust={b["load"]}')
 if a['load']=='OK' and b['load']=='OK':
  for tx,record in a['transactions'].items():
   other=b['transactions'][tx]; same=record['messages']==other['messages']
   lines.append(f'  tx={tx}/{record["name"]}: ordered messages native={len(record["messages"])} Rust={len(other["messages"])} equal={same}')
   if not same: lines.append('    native='+repr(record['messages'])+' Rust='+repr(other['messages']))
assert r['before-native']==r['after-native'], 'native before/after changed'
for case in ['positive','negative','phases','values']:
 assert r['after-native'][case]['load']==r['after-rust'][case]['load']=='OK'
 for t in r['after-native'][case]['transactions']:
  if t=='6': continue # measured absence difference retained, not counted as parity
  assert r['after-native'][case]['transactions'][t]['messages']==r['after-rust'][case]['transactions'][t]['messages'],(case,t)
assert r['before-rust']['positive']['load']==r['before-rust']['negative']['load']=='ERROR'
assert r['after-native']['positive']['transactions']['0']['messages']==[['204399','protocol-count-one'.encode().hex(),'31']]
assert r['after-native']['negative']['transactions']['0']['messages']==[]
for case in ['malformed-4','malformed-5','malformed-6','malformed-7']:
 assert all(r[side][case]['load']=='ERROR' for side in r)
for side in ['after-native','after-rust']:
 for t in r[side]['phases']['transactions'].values():
  assert not any(m[0] in ['205102','205202','205502'] for m in t['messages'])
(out/'ordered.json').write_text(json.dumps(r,indent=2)+'\n')
(out/'comparison.txt').write_text('\n'.join(lines)+'\nSCOPED ASSERTIONS PASSED; ABSENCE DIFFERENCE REMAINS\n')
print('\n'.join(lines))
