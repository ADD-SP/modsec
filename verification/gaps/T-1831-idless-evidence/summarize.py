from pathlib import Path
import re,json
p=Path(__file__).parent; out={}
for f in sorted((p/'raw').glob('*.conf.stdout')):
 s=f.read_text(); rec=[x for x in s.splitlines() if x.startswith('RETAINED ')]
 host=[x.replace('HOST ','RETAINED ',1) for x in s.splitlines() if x.startswith('HOST ')]
 assert rec==host, f
 events={}
 for tx in range(1,5):
  events[tx]=[x for x in rec if x.startswith(f'RETAINED tx={tx} ')]
 def striptx(v): return [re.sub(r'tx=\d+','tx=N',x) for x in v]
 assert striptx(events[1])==striptx(events[3])
 assert striptx(events[2])==striptx(events[4])
 out[f.name]={'load': re.search(r'^LOAD (-?\d+)',s,re.M).group(1),
 'phase_calls':len(re.findall(r'^PHASE ',s,re.M)), 'host_equals_retained':True,
 'events':events}
(p/'summary.json').write_text(json.dumps(out,indent=2)+'\n')
print('configs',len(out),'accepted',sum(int(x['load'])>=0 for x in out.values()),'phase calls',sum(x['phase_calls'] for x in out.values()))
