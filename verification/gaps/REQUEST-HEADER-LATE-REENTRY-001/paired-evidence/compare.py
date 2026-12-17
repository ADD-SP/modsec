from pathlib import Path
import json,sys
p=Path(__file__).resolve().parent
stage=sys.argv[1] if len(sys.argv)>1 else 'before'
def parse(path):
 records={}; key=None
 for line in path.read_text().splitlines():
  a=line.split('|')
  if a[0]=='STEP':
   key=(a[1],a[2]);records[key]={'return':a[3],'messages':[]}
  elif a[0]=='MSG':records[key]['messages'].append(a[1:])
 return records
allrecords={}; comparisons=[]
for conf in ('public','counter','known'):
 for sched in ('normal','early','late','twice'):
  native=parse(p/'raw'/stage/f'native-{conf}-{sched}.txt')
  for scheme in ('native','rust-default','rust-opt'):
   d=parse(p/'raw'/stage/f'{scheme}-{conf}-{sched}.txt')
   allrecords[f'{scheme}-{conf}-{sched}']=[dict(id=k[0],stage=k[1],**v) for k,v in d.items()]
   if scheme=='native':continue
   for k,v in d.items():
    comparisons.append(dict(config=conf,schedule=sched,scheme=scheme,id=k[0],stage=k[1],messages_equal=v['messages']==native[k]['messages']))
# All return values observed, never infer outcome from native integer 1.
assert all(v['return'] in ('1','Ok(Continue)') for rs in allrecords.values() for v in rs)
# Early/default finalized idempotence is intentionally different. Opt logging should match
# in all non-late schedules. The late mismatch is a BEFORE assertion, not a passing parity claim.
assert all(c['messages_equal'] for c in comparisons if c['scheme']=='rust-opt' and c['schedule'] in ('normal','early'))
if stage=='before':
 assert any(not c['messages_equal'] for c in comparisons if c['scheme']=='rust-opt' and c['schedule']=='late' and c['stage']=='late_headers1')
# Explicit retained count witness and immutable historical expanded metadata.
x=parse(p/'raw'/stage/'native-counter-twice.txt')
m=x[('quince-P.81','late_headers2')]['messages']
assert m[0]==['96501','fruit quince count','count=1','fruit-v1','2','fruit,']
assert m[-1]==['96501','fruit quince count','count=3','fruit-v1','2','fruit,']
y=parse(p/'raw'/stage/'native-public-late.txt')
assert [int(v[0]) for v in y[('quince-P.81','late_headers1')]['messages']]==[96431,96432,96431]
assert [int(v[0]) for v in y[('quince-P.81','logging2')]['messages']]==[96431,96432,96431,96432]
assert [int(v[0]) for v in y[('loquat-L.83','late_headers1')]['messages']]==[96435,96435]
assert not y[('damson-N.82','logging2')]['messages']
for tx in ('quince-P.81','quince-F.84'):
 assert [int(v[0]) for v in y[(tx,'logging1')]['messages']]==[96431,96432]
known=parse(p/'raw'/stage/'native-known-normal.txt')
assert [int(v[0]) for v in known[('quince-P.81','headers')]['messages']]==[96431,96433,96434]
(p/f'{stage}-normalized.json').write_text(json.dumps(allrecords,indent=2)+'\n')
(p/f'{stage}-comparison.json').write_text(json.dumps(comparisons,indent=2)+'\n')
summary={'observed_snapshots':sum(map(len,allrecords.values())),'comparisons':len(comparisons),'equal':sum(c['messages_equal'] for c in comparisons),'different':sum(not c['messages_equal'] for c in comparisons),'assertions':'passed (scoped expectations; NOT general parity)'}
(p/f'{stage}-summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary))
