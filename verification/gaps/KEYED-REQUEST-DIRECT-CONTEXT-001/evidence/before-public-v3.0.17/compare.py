from pathlib import Path
import json,collections
p=Path('/tmp/t1586-before'); out={}
for f in sorted(p.glob('*.native.raw')):
 c=f.name[:-11]
 def rows(path): return [x for x in path.read_text().splitlines() if x.startswith('MESSAGE\t')]
 n=rows(f); r=rows(p/(c+'.rust.raw')); assert len(n)==len(r),(c,len(n),len(r))
 diffs=[]
 for a,b in zip(n,r):
  aa=a.split('\t');bb=b.split('\t'); assert aa[1:3]==bb[1:3],(a,b)
  if a!=b:diffs.append({'case':aa[1],'id':aa[2],'native':aa[3:],'rust':bb[3:]})
 out[c]={'rows':len(n),'diffs':diffs}
 print(c,'rows',len(n),'differences',len(diffs),'ids',dict(collections.Counter(x['id'] for x in diffs)))
p.joinpath('comparison.json').write_text(json.dumps(out,indent=2)+'\n')
for c in ['ab-none','ba-none','legacy-ab','legacy-ba']:
 print('\n'+c)
 for d in out[c]['diffs'][:4]: print(d)
