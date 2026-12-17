from pathlib import Path
import collections,json
p=Path('/tmp/probe923'); report={}
for conf in ['labels','counts']:
 a=(p/f'native-{conf}.out').read_text().splitlines();b=(p/f'rust-{conf}.out').read_text().splitlines()
 def records(lines):
  return [l for l in lines if l.startswith(('MSG|','TX|'))]
 x,y=records(a),records(b);(p/f'native-{conf}.normalized').write_text('\n'.join(x)+'\n');(p/f'rust-{conf}.normalized').write_text('\n'.join(y)+'\n')
 import difflib
 (p/f'{conf}.diff').write_text('\n'.join(difflib.unified_diff(x,y,fromfile='native',tofile='rust'))+'\n')
 def grouped(v):
  d=collections.defaultdict(list)
  for l in v:
   f=l.split('|');d[(f[1],f[2])].append(l)
  return d
 gx,gy=grouped(x),grouped(y);mismatches=[]
 for k in gx:
  if gx[k]!=gy[k]:mismatches.append({'case':k[0],'phase':k[1],'native_only':[l for l in gx[k] if l not in gy[k]],'rust_only':[l for l in gy[k] if l not in gx[k]]})
 report[conf]={'snapshots':len(gx),'matching_snapshots':sum(gx[k]==gy[k] for k in gx),'native_phase_returns':dict(collections.Counter(l.split('|')[-1] for l in a if l.startswith('PHASE|'))),'rust_phase_results':dict(collections.Counter(l.split('|')[-1] for l in b if l.startswith('PHASE|'))),'mismatches':mismatches}
(p/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
for c,r in report.items():
 print(c,'snapshots',r['snapshots'],'matching',r['matching_snapshots'],'mismatch',len(r['mismatches']))
 for m in r['mismatches'][:3]:print(m)
