from pathlib import Path
import json
p=Path(__file__).parent
rows=[]
for f in sorted((p/'cases').glob('*.conf')):
 n=f.stem
 texts={e:(p/'raw'/f'{n}.{e}.txt').read_text() for e in ['native','native-fa120','rust-before','rust-fa120']}
 rec={e:[s for s in t.splitlines() if s.startswith('record ')] for e,t in texts.items()}
 a=rec['native-fa120'];b=rec['rust-fa120']
 rows.append({'case':n,'native_raw_repeat_identical':texts['native']==texts['native-fa120'],'ordered_snapshots_native':len(a),'ordered_snapshots_after':len(b),'missing_count1_snapshots':sum(' id=954006 ' in x for x in a)-sum(' id=954006 ' in x for x in b),'diagnostic_other_snapshots_equal': [x for x in a if ' id=954006 ' not in x]==[x for x in b if ' id=954006 ' not in x],'before_errors':sorted(set(s.split('result=',1)[1] for s in texts['rust-before'].splitlines() if 'result=Err' in s)),'after_errors':sorted(set(s.split('result=',1)[1] for s in texts['rust-fa120'].splitlines() if 'result=Err' in s))})
(p/'combined-observations-fa120.json').write_text(json.dumps(rows,indent=2)+'\n')
print('Native exact raw repeat:',sum(r['native_raw_repeat_identical'] for r in rows),'/',len(rows))
print('Count-message discrepancy cases:',','.join(r['case'] for r in rows if r['missing_count1_snapshots']))
print('Other snapshots equal (DIAGNOSTIC NOT PARITY):',sum(r['diagnostic_other_snapshots_equal'] for r in rows),'/',len(rows))
