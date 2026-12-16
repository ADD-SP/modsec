from pathlib import Path
import json,csv
root=Path(__file__).resolve().parent
def parse(path):
 lines=path.read_text().splitlines(); tx=[]; accepted=any(x.startswith('load_raw=') and int(x[9:])>=0 or x=='load=accepted' for x in lines)
 for l in lines:
  if l.startswith('tx='):tx.append({'header':l,'events':[]})
  elif l.split('|')[0].isdigit() and '|' in l:tx[-1]['events'].append(l)
 return {'accepted':accepted,'transactions':tx}
records=[]
for path in sorted((root/'fixtures').glob('*.conf')):
 n=path.stem; native=parse(root/'raw-final'/f'{n}.native.stdout'); rust=parse(root/'raw-final'/f'{n}.rust-after.stdout')
 records.append({'fixture':n,'native':native,'rust_after':rust})
(root/'ordered-observations-after.json').write_text(json.dumps(records,indent=2)+'\n')
with (root/'comparison-after.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t'); w.writerow(['fixture','transaction','native_accepted','rust_accepted','native_primary','rust_primary','native_events_ordered','rust_events_ordered','equal_event_projection'])
 for row in records:
  n=row['native']; r=row['rust_after']
  for i in range(max(len(n['transactions']),len(r['transactions']),1)):
   a=n['transactions'][i]['events'] if i<len(n['transactions']) else []; b=r['transactions'][i]['events'] if i<len(r['transactions']) else []
   primary=lambda es:next((x for x in es if x.startswith('91001|')),'<absent>')
   w.writerow([row['fixture'],i+1,n['accepted'],r['accepted'],primary(a),primary(b),' ; '.join(a),' ; '.join(b),a==b])
print('fixtures',len(records),'accepted',*[sum(x[k]['accepted'] for x in records) for k in ['native','rust_after']])
print('transactions',*[sum(len(x[k]['transactions']) for x in records) for k in ['native','rust_after']])
print('whole config ordered projection equal',sum(x['native']['accepted']==x['rust_after']['accepted'] and [t['events'] for t in x['native']['transactions']]==[t['events'] for t in x['rust_after']['transactions']] for x in records))
for x in records:
 if x['fixture'].startswith('new-action-') and x['fixture'].endswith('-log') and all(x[k]['transactions'] for k in ['native','rust_after']):
  print(x['fixture'],*[next((e for e in x[k]['transactions'][0]['events'] if e.startswith('91001|')),'<absent>') for k in ['native','rust_after']],sep='\t')
