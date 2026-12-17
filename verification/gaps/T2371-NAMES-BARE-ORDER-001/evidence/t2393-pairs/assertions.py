from pathlib import Path
import json,sys,hashlib
p=Path(__file__).parent;label=sys.argv[1];s=json.loads((p/label/'comparison.json').read_text());by={v['configuration']:v for v in s}
checks=0
def require(x):
 global checks
 assert x
 checks+=1
def case(name,tx):return next(c for c in by[name]['cases'] if c['tx']==tx)
def final(name,tx,engine):return [(r['rule'],r['message'],r['data']) for r in case(name,tx)[engine+'_final']]
# Explicit native known-answer observations, separate from parity.
require(final('public-minimal','forward','native')==[(237171,'fruit','ARGS_NAMES:nashi=nashi'),(237172,'later','3|ARGS_NAMES:nashi|seed/ARGS_NAMES:nectarine/ARGS_NAMES:nectarine/ARGS_NAMES:nashi')])
require(final('public-minimal','mirror','native')==[(237171,'fruit','ARGS_NAMES:nectarine=nectarine'),(237172,'later','3|ARGS_NAMES:nectarine|seed/ARGS_NAMES:nashi/ARGS_NAMES:nashi/ARGS_NAMES:nectarine')])
require(final('public-minimal','negative','native')==[(237172,'later','0|empty|seed')])
require(final('public-duplicate','exact','native')==[(229101,'fruit','ARGS_NAMES:PeAcH=peach'),(229102,'fruit','5')])
require(final('public-literal','exact','native')==[(229110,'fruit','ARGS_NAMES:PEACH=peach'),(229111,'fruit','ARGS_NAMES:PEACH')])
require(final('public-literal','reverse','native')==[(229110,'fruit','ARGS_NAMES:Peach=peach')])
require(final('public-duplicate','negative','native')==[])
require(final('public-literal','negative','native')==[])
for name,v in by.items():
 rows=[line.split('\t') for line in (p/(name+'.tsv')).read_text().splitlines()]
 for engine in ['native','rust']:
  raw=(p/label/(name+'.'+engine+'.raw')).read_text()
  require('LOAD accepted' in raw if engine=='rust' else any(l.startswith('LOAD ') and int(l.split()[1])>=0 for l in raw.splitlines()))
  statuses=[l for l in raw.splitlines() if l.startswith('STATUS ')]
  require(len(statuses)==len(rows)*(6 if engine=='native' else 5))
  require(all(l.endswith(' 1') for l in statuses) if engine=='native' else all(l.endswith('Ok(Continue)') for l in statuses))
  for tx,method,uri,body in rows:
   rs=final(name,tx,engine)
   if name.startswith('public'):continue
   # Test method and complete URI independently from the fruit selector.
   require(rs[:2]==[(239390,'method',method),(239391,'uri',uri)])
   family=name.split('-')[0].upper();phase=int(name.split('-')[1][1:]);labels=('nectarine','nashi') if name.endswith('original') else ('apricot','apple')
   query=uri.split('?',1)[1] if '?' in uri else ''
   fields=[]
   if family!='ARGS_POST_NAMES':fields+=query.split('&') if query else []
   if family!='ARGS_GET_NAMES' and phase==2:fields+=body.split('&') if body else []
   count=sum(f.split('=',1)[0].lower() in labels for f in fields)
   fruit=[r for r in rs if r[0]==239301];later=[r for r in rs if r[0]==239302]
   require(len(fruit)==int(count>0));require(len(later)==1)
   require(int(later[0][2].split('|')[0])==count)
   if not count:require(later[0][2]=='0|empty|seed')
# Equality is an actual observation, not implied by passing cardinality assertions.
if label=='before':require(sum(c['equal'] for v in s for c in v['cases'])==179)
else:require(all(c['equal'] for v in s for c in v['cases']))
identity=json.loads((p/label/'identity.json').read_text())
for name,meta in identity.items():
 f=p/name;st=f.stat();require(meta['sha256']==hashlib.sha256(f.read_bytes()).hexdigest());require(meta['inode']==st.st_ino and meta['device']==st.st_dev and meta['size']==st.st_size)
print('PASS',checks,'explicit assertions;',label,'parity =',all(c['equal'] for v in s for c in v['cases']))
