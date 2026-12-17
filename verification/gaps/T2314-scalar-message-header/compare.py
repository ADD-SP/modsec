from pathlib import Path
import json,sys
p=Path(__file__).resolve().parent
rustdir=Path(sys.argv[1]);nativedir=p/'before'
records={};checks=[]
def check(name,ok):
 checks.append({'assertion':name,'passed':bool(ok)})
def read(file):
 lines=file.read_text().splitlines();o={'load':lines[0].split('\t')[1],'returns':[],'snapshots':[]}
 for l in lines[1:]:
  v=l.split('\t')
  if v[0]=='RETURN':o['returns'].append({'transaction':v[1],'phase':int(v[2]),'raw':v[3]})
  if v[0]=='SNAP':o['snapshots'].append({'transaction':v[1],'phase':int(v[2]),'messages':[{'id':int(a),'message':bytes.fromhex(b).decode(),'logdata':bytes.fromhex(c).decode()} for a,b,c in (x.split(':') for x in v[3:])]})
 return o
for f in sorted((p/'fixtures').glob('*.conf')):
 name=f.stem; n=read(nativedir/f'{name}.native.out');r=read(rustdir/f'{name}.rust.out');records[name]={'native':n,'rust':r,'load_equal':n['load']==r['load'],'ordered_snapshots_equal':n['snapshots']==r['snapshots'] if n['load']==r['load']=='accept' else None}
 check(name+' native accepts',n['load']=='accept')
 seed,kind=name.split('-');base=int(seed=='pear');active=kind in ['bare','quoted']
 for eng,o in [('native',n),('rust',r)]:
  if o['load']!='accept':continue
  check(name+' '+eng+' all 55 phase completions',len(o['returns'])==55 and all(t['raw']==('1' if eng=='native' else 'Ok(Continue)') for t in o['returns']))
  for snap in o['snapshots']:
   if snap['phase']!=1:continue
   tx=snap['transaction'];count=base+(2 if tx=='two-hits' else int(tx in ['hit','hit-miss','miss-hit','lower-label','upper-label']))*int(active)
   ms=snap['messages'];data=next(m['logdata'] for m in ms if m['id']==941003)
   check(f'{name} {eng} {tx} count and original/addition witness',data.split('|')[0]==str(count))
   check(f'{name} {eng} {tx} retained rule multiplicity',sum(m['id']==941002 for m in ms)==int(count>0))
   check(f'{name} {eng} {tx} later TX effect predicate',sum(m['id']==941005 for m in ms)==int(count>0))
   check(f'{name} {eng} {tx} count predicate',sum(m['id']==941004 for m in ms)==int(count==2))
   check(f'{name} {eng} {tx} actual method witness',any(m['id']==941006 for m in ms))
   if tx=='fresh-missing':check(f'{name} {eng} fresh reset',data==('1|start/TX:kernel|pear' if base else '0|start|none'))
  check(f'{name} {eng} phase2 readback and later action',all(any(m['id']==941007 and m['logdata'].endswith('|quince' if any(z['id']==941005 for z in s['messages']) else '|') for m in s['messages']) for s in o['snapshots'] if s['phase']==2))
 if kind in ['mismatch','control']:check(name+' control ordered equality',n['snapshots']==r['snapshots'])
summary={'configs':len(records),'native_accepted':sum(x['native']['load']=='accept' for x in records.values()),'rust_accepted':sum(x['rust']['load']=='accept' for x in records.values()),'load_differences':sum(not x['load_equal'] for x in records.values()),'paired_snapshots_equal':sum(len(x['native']['snapshots']) for x in records.values() if x['ordered_snapshots_equal'] is True),'paired_snapshots_different':sum(sum(a!=b for a,b in zip(x['native']['snapshots'],x['rust']['snapshots'])) for x in records.values() if x['ordered_snapshots_equal'] is False),'assertions':len(checks),'assertions_failed':sum(not x['passed'] for x in checks)}
(rustdir/'normalized.json').write_text(json.dumps(records,indent=2)+'\n');(rustdir/'assertions.json').write_text(json.dumps(checks,indent=2)+'\n');(rustdir/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary));sys.exit(int(any(not x['passed'] for x in checks)))
