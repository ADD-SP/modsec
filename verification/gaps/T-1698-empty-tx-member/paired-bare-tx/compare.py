import json,re
from pathlib import Path
root=Path(__file__).resolve().parent
fixtures=root.parent/'t1698-native'/'fixtures'
def parse(p,native):
 text=p.read_text(); head=text.split('transaction=')[0]; tx=[]
 for part in text.split('transaction=')[1:]:
  entry={'input':part.splitlines()[0],'phase':re.search(r'^processRequestHeaders=(.*)$',part,re.M)[1],
   'messages':[{'order':int(m[1]),'id':int(m[2]),'msg':json.loads(m[3]),'data':json.loads(m[4])} for m in re.finditer(r'^message order=(\d+) id=(\d+) msg=(".*?") data=(".*")$',part,re.M)],
   'host_readbacks':[line for line in part.splitlines() if line.startswith('readback ')]}
  if native: entry['processURI']=re.search(r'^processURI=(.*)$',part,re.M)[1]
  else: entry['request_construction']='ok; no separate processURI API'
  tx.append(entry)
 return {'load':head.strip(),'transactions':tx}
report={}
for f in sorted(fixtures.glob('*.conf')):
 name=f.stem
 n=parse(root.parent/'t1698-native'/'raw'/f'{name}.stdout',True)
 p=parse(root/'raw'/f'prior-{name}.stdout',False)
 c=parse(root/'raw'/f'fixed-{name}.stdout',False)
 assert len(n['transactions'])==3
 if name=='public-7764104556-empty':
  assert len(p['transactions'])==len(c['transactions'])==3
  for a,b,d in zip(n['transactions'],p['transactions'],c['transactions']):
   assert a['phase']=='1' and a['processURI']=='1'
   assert b['phase']=='Err(State(InvalidName("")))' and not b['messages']
   assert d['phase']=='Ok(Continue)' and a['messages']==d['messages']
  result='corrected continuation/messages match native; prior runtime divergence confirmed; host empty-name validation is not native API parity'
 else:
  assert not p['transactions'] and not c['transactions']
  assert 'unsupported count target' in p['load'] and 'unsupported count target' in c['load']
  result='both Rust revisions reject at load; native accepts; no Rust transaction silently skipped or counted as compatible'
 report[name]={'native':n,'prior':p,'corrected':c,'comparison':result}
(root/'normalized.json').write_text(json.dumps(report,indent=2)+'\n')
for name,r in report.items(): print(f'{name}: {r["comparison"]}')
