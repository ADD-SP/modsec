import json,sys
from pathlib import Path
p=Path(sys.argv[1]); out=p/'normalized';out.mkdir(exist_ok=True)
def decode(x):return bytes.fromhex(x).decode('utf-8')
def parse(path):
 txs=[];current=None;snap=None;pending=[]
 for line in path.read_text().splitlines():
  a=line.split('\t'); k=a[0]
  if k=='LOAD':load=a[1]=='1'
  elif k=='TX':
   current={'index':int(a[1]),'method':a[2],'stages':{},'readback':None};txs.append(current)
  elif k=='S':pending.append({'rule':int(a[1]),'message':decode(a[2])})
  elif k=='R':phase=a[1];current['stages'][phase]={'raw_return':a[2],'server':pending};pending=[]
  elif k=='D':current['stages'][a[1]]['intervention']={'active':a[2]=='1','status':int(a[3]),'path':decode(a[4])}
  elif k=='SNAP':
   snap={'tx':{},'messages':[]}
   if a[1]=='readback':current['readback']=snap
   else: current['stages'][a[1]]['snapshot']=snap
  elif k=='T':snap['tx'][a[1]]=None if a[2]=='-' else decode(a[2])
  elif k=='M':snap['messages'].append({'occurrence':int(a[1]),'rule':int(a[2]),'message':decode(a[3]),'data':decode(a[4]),'tags':[decode(x)for x in a[5].split(',')if x],'rev':decode(a[6]),'ver':decode(a[7]),'severity':int(a[8]),'disruptive':a[9]=='1','noaudit':a[10]=='1'})
 assert not pending
 return {'accepted':load,'transactions':txs}
def compare(a,b,path=''):
 dif=[]
 if isinstance(a,dict)and isinstance(b,dict):
  for k in sorted(a.keys()|b.keys()):
   if k=='raw_return':continue # kept in normalized native form; compared separately for successful phase return
   dif+=compare(a.get(k),b.get(k),path+'/'+str(k))
 elif isinstance(a,list)and isinstance(b,list):
  if len(a)!=len(b):dif.append({'path':path+'/length','native':len(a),'rust':len(b)})
  for i,(x,y)in enumerate(zip(a,b)):dif+=compare(x,y,path+'/'+str(i))
 elif a!=b:dif.append({'path':path,'native':a,'rust':b})
 return dif
summary={}
for file in sorted(p.glob('*.native.txt')):
 name=file.name[:-11];a=parse(file);b=parse(p/f'{name}.rust.txt')
 for e,x in [('native',a),('rust',b)]: (out/f'{name}.{e}.json').write_text(json.dumps(x,indent=2)+'\n')
 d=compare(a,b);(out/f'{name}.differences.json').write_text(json.dumps(d,indent=2)+'\n')
 assert all(v['raw_return']=='1' for t in a['transactions']for v in t['stages'].values())
 assert all(v['raw_return'].startswith('Ok(') for t in b['transactions']for v in t['stages'].values())
 summary[name]={'transactions':len(a['transactions']),'successful_phase_returns':sum(len(t['stages'])for t in a['transactions']),'differences':len(d),'difference_paths':sorted(set(x['path'].rsplit('/',1)[-1] for x in d))}
# Nonempty known structured facts and a deliberate metadata mutation must be seen.
assert a['accepted'] and len(a['transactions'])==3
import copy
z=copy.deepcopy(a);z['transactions'][0]['readback']['messages'][0]['message']='fault-control';assert compare(a,z)
assert compare(a,a)==[]
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
