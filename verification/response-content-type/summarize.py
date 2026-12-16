from pathlib import Path
import re,json
p=Path(__file__).parent/'results'
def parse(side):
 cases={};case=None
 for line in (p/(side+'.raw')).read_text().splitlines():
  if line.startswith('CASE '):
   _,case,_,load=line.split();cases[case]={'load':load,'observations':[]}
  elif line.startswith('TX '):
   a,b=line.split(' MESSAGES',1);a=a.replace('RESULT 1','RESULT Ok(Continue)');cases[case]['observations'].append(a+' MESSAGES'+b)
  elif line.startswith('ERROR '):cases[case]['error']=line[6:]
 return cases
sides=[s for s in ['native','before','fork','fixed'] if (p/(s+'.raw')).exists()]
all={s:parse(s) for s in sides}
(p/'normalized.json').write_text(json.dumps(all,indent=2)+'\n')
rows=[]
for s in sides:
 if s=='native':continue
 for case,n in all['native'].items():
  r=all[s][case]
  status='SAME' if (n['load']==r['load'] and n['observations']==r['observations']) else ('LOAD_DIFFERENCE' if n['load']!=r['load'] else 'EXECUTION_DIFFERENCE')
  rows.append(f'{s}\t{case}\t{n["load"]}\t{r["load"]}\t{status}\n')
(p/'comparison.tsv').write_text('side\tcase\tnative_load\trust_load\tcomparison\n'+''.join(rows))
from collections import Counter
for s in sides:
 print(s,Counter(x['load'] for x in all[s].values()))
 if s!='native':print(Counter(r.strip().split('\t')[-1] for r in rows if r.startswith(s+'\t')))
