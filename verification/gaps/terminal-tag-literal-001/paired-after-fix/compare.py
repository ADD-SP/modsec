from pathlib import Path
import json
r=Path('/tmp/p2048/evidence')
def parse(name):
 out={}
 for line in (r/(name+'.raw')).read_text().splitlines():
  f=line.split('\t')
  if f[0] in ('LOAD','COUNT','MSG','TAG'):
   case=Path(f[1]).stem
   out.setdefault(case,[]).append([f[0],*f[2:]])
 (r/(name+'.projection.json')).write_text(json.dumps(out,indent=2)+'\n')
 return out
rust,native=parse('rust'),parse('native')
report=[]
for case in rust:
 same=rust[case]==native[case]
 report.append({'case':case,'rust':rust[case][0][-1],'native':native[case][0][-1],'projection_equal':same})
 if same and rust[case][0][-1]=='OK':
  counts=[int(x[-1]) for x in rust[case] if x[0]=='COUNT' and x[2]=='logging']
  positive=2 if case.startswith('original') or case=='closed-next' else 1
  assert counts==[positive,0,positive,0],(case,counts)
  # No messages at connection; retained messages stable through logging.
  for n in range(4):
   msgs=[x for x in rust[case] if x[0]=='MSG' and x[1]==str(n)]
   assert not any(x[2]=='connection' for x in msgs)
   for phase in ('body','response_headers','response_body','logging'):
    assert [x[3:] for x in msgs if x[2]==phase]==[x[3:] for x in msgs if x[2]=='headers']
for case in ('original-after','minimal-after'):
 assert rust[case]==native[case]
 tags=[x[-1] for x in rust[case] if x[0]=='TAG' and x[1]=='0' and x[2]=='logging']
 assert tags[-1]=='68617a656c2209'
 if case=='original-after':
  assert tags==['6c696e656e','6269726368','6269726368','68617a656c2209']
  msgs=[x for x in rust[case] if x[0]=='MSG' and x[1]=='0' and x[2]=='logging']
  assert [(x[4],x[5]) for x in msgs]==[('202001','496e646578'),('202002','4c6162656c73')]
# Explicit known differing observations remain in evidence, never filtered away.
assert [x['case'] for x in report if not x['projection_equal']]==['open-no-outer','bad-after-text']
(r/'summary.json').write_text(json.dumps(report,indent=2)+'\n')
for x in report:
 print(x['case'],x['rust'],x['native'],'SAME' if x['projection_equal'] else 'DIFFERENT')
print('Known-answer assertions PASSED; 17 agreeing physical configurations, 2 retained out-of-scope load differences.')
