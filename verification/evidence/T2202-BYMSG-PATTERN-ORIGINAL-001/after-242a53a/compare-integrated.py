from pathlib import Path
import json
p=Path(__file__).parent
result=[]
for f in sorted((p/'fixtures').glob('*.conf')):
 stem=f.stem
 new={e:(p/'after-242a53a'/f'{stem}.{e}.obs').read_text().splitlines() for e in ['native','rust']}
 record={'fixture':stem,'equal':new['native']==new['rust'],'differing_ordered_rows':[{'native':n,'rust':r} for n,r in zip(new['native'],new['rust']) if n!=r]}
 assert len(new['native'])==len(new['rust'])
 for e in ['native','rust']:
  record[e+'_stable_vs_ffab478']=new[e]==(p/'after-ffab478'/f'{stem}.{e}.obs').read_text().splitlines()
  raw=(p/'after-242a53a'/f'{stem}.{e}.stdout').read_text().splitlines()
  record[e+'_load']=[l for l in raw if l.startswith('LOAD ')]
  record[e+'_return_values']=sorted(set(' '.join(l.split()[2:]) for l in raw if l.startswith('RETURN ')))
 result.append(record)
(p/'integrated-comparison.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result,indent=2))
