from pathlib import Path
import json,sys,collections,hashlib
root=Path(__file__).resolve().parents[1]
manifest=json.loads((root/'manifest.json').read_text())
def unhex(s):return bytes.fromhex(s).decode('utf-8')
def parse(p):
 rows=[];meta={}
 for line in p.read_text().splitlines():
  t=line.split('\t')
  if t[0]=='BEGIN': r=dict(index=int(t[1]),uri=unhex(t[2]),messages=[],stages=[],tx={});rows.append(r)
  elif t[0]=='STAGE':r['stages'].append(t[1:])
  elif t[0]=='MESSAGE':r['messages'].append(dict(rule_id=int(t[1]),phase=t[2],message=unhex(t[3]),logdata=unhex(t[4])))
  elif t[0]=='TX':r['tx'][t[1]]=unhex(t[2])
  elif t[0] in ('LOAD','VERSION','ERROR'):meta[t[0]]=t[1:]
 return dict(meta=meta,rows=rows)
def projection(r):return [(m['rule_id'],m['message'],m['logdata']) for m in r['messages']]
labels=sys.argv[1:] or ['before']
records=[];summary={l:dict(total=0,equal=0,configurations={}) for l in labels}
for m in manifest:
 native=parse(root/'results'/f'native-{m["name"]}.raw')
 for label in labels:
  rust=parse(root/'results'/f'{label}-{m["name"]}.raw')
  assert len(native['rows'])==len(rust['rows'])==16
  eq=0;counts=True
  for n,r in zip(native['rows'],rust['rows']):
   assert (n['index'],n['uri'])==(r['index'],r['uri'])
   same=projection(n)==projection(r);eq+=same
   def events(x):return [a for a in x['messages'] if a['rule_id']==m['event_id']]
   counts=counts and len(events(n))==len(events(r))
   records.append(dict(configuration=m['name'],label=label,equal_ordered_messages=same,equal_event_count=len(events(n))==len(events(r)),native=n,rust=r))
  summary[label]['total']+=16;summary[label]['equal']+=eq
  summary[label]['configurations'][m['name']]=dict(equal=eq,total=16,equal_event_counts=counts)
(root/'comparison.json').write_text(json.dumps(dict(summary=summary,records=records),indent=2)+'\n')
print(json.dumps(summary,indent=2))
# Original public observation and synthetic fixture assertion status are separate from equality.
checks=[]
for label in labels:
 for rec in [x for x in records if x['label']==label and x['configuration']=='harvest-mm1-cap1-lower1' and x['native']['index']==0]:
  for side,expected in [('native',['Lime','lime','Guava','guava']),('rust',['Lime','lime','Guava','guava'])]:
   vals=[m['logdata'].split(';')[0][2:] for m in rec[side]['messages'] if m['rule_id']==214801]
   checks.append(dict(label=label,side=side,assertion='public observed event ordering',actual=vals,expected=expected,passed=vals==expected))
(root/'assertions.json').write_text(json.dumps(checks,indent=2)+'\n')
