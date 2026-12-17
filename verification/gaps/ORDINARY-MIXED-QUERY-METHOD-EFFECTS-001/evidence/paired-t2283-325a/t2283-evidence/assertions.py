from pathlib import Path
import json,sys
p=Path('/tmp/t2283-evidence');label=sys.argv[1];allrec=json.loads((p/f'{label}-normalized.json').read_text());checks=[]
def check(name,ok):
 checks.append({'assertion':name,'passed':bool(ok)})
def snap(config,engine,tx,phase):return next(r['messages'] for r in allrec[config][engine] if r['tx']==tx and r['phase']==phase)
for engine in ['native',label]:
 check(engine+' method/URI known control exact order',[m['id'] for m in snap('controls',engine,0,1)]==[228390,228391])
 check(engine+' method/URI negative no messages',snap('controls',engine,1,5)==[])
 for config,engines in allrec.items():
  for s in engines[engine]:
   ids=[m['id'] for m in s['messages']]
   check(f'{engine}/{config}/{s["tx"]}/{s["phase"]} single retained message per ID',len(ids)==len(set(ids)))
  # At each later phase, previous retained messages persist in order unchanged.
  rs=engines[engine]
  for prev,now in zip(rs,rs[1:]):
   if prev['tx']==now['tx']:check(f'{engine}/{config}/{now["tx"]}/{now["phase"]} prior retained prefix',now['messages'][:len(prev['messages'])]==prev['messages'])
  # Later TX/capture witnesses preserve actual first witness state.
  if not config.startswith('public') and config!='controls':
   for tx in range(9):
    ms=snap(config,engine,tx,5);w=[m['data'] for m in ms if 228311<=m['id']<=228315]
    check(f'{engine}/{config}/{tx} same TX/capture later witness',bool(w) and len(set(w))==1)
# Explicit native known public observations, not assumptions imposed on Rust.
for tx,msg,data in [(0,'fruit=Guava;name=REQUEST_METHOD','n=2'),(1,'fruit=Guava;name=ARGS_GET:extra','n=3')]:
 check(f'native public-get {tx} cited observable',snap('public-get','native',tx,1)==[{'id':227941,'msg':msg,'data':data}])
check('native public-post cited observable',snap('public-post','native',0,2)==[{'id':227941,'msg':'fruit=Guava;name=ARGS_POST:basket','data':'n=2'}])
check('native public-get miss',snap('public-get','native',2,5)==[])
check('native public-post miss',snap('public-post','native',1,5)==[])
(p/f'{label}-assertions.json').write_text(json.dumps(checks,indent=2))
print('assertions',len(checks),'passed',sum(x['passed'] for x in checks)); assert all(x['passed'] for x in checks)
