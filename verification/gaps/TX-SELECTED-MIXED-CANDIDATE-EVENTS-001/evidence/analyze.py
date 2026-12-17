from pathlib import Path
import json
r=Path('/tmp/paired2057'); report={}
for f in sorted(r.glob('*.conf')):
 name=f.stem
 obs={side:[l for l in (r/'results'/f'{name}.{side}.out').read_text().splitlines() if l.startswith('OBS ')] for side in ['pre','post','native']}
 native={tuple(l.split(' ',4)[1:3]):l for l in obs['native']}
 diffs={}
 for side in ['pre','post']:
  actual={tuple(l.split(' ',4)[1:3]):l for l in obs[side]}
  diffs[side]=[{'key':k,'rust':actual.get(k),'native':native.get(k)} for k in sorted(actual.keys()|native.keys()) if actual.get(k)!=native.get(k)]
 report[name]={'counts':{s:len(v) for s,v in obs.items()},'diffs':diffs,'observations':obs,'ordered_equal':{s:obs[s]==obs['native'] for s in ['pre','post']}}
 print(name,report[name]['counts'],'diffs', {s:len(v) for s,v in diffs.items()})
(r/'normalized.json').write_text(json.dumps(report,indent=2)+'\n')
