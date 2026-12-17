from pathlib import Path
import json,re
r=Path(__file__).resolve().parent
summary=[]
for v in ['nested','flat','altered']:
 d=r/v
 records={}
 for engine in ['native','rust-before','rust-after']:
  p=d/(engine+'.raw')
  if not p.exists(): continue
  cases={}; current=None
  for line in p.read_text().splitlines():
   if line.startswith('CASE '):current=line[5:];cases[current]={'messages':[],'returns':[],'reads':[]}
   elif current and line.startswith('MSG '):
    x=line[4:].split(' ',1);cases[current]['messages'].append({'id':int(x[0]),'text':x[1]})
   elif current and (line.startswith('PHASE ') or line.startswith('URI ')):cases[current]['returns'].append(line)
   elif current and line.startswith('READ '):cases[current]['reads'].append(line)
  records[engine]=cases
  (d/(engine+'.normalized.json')).write_text(json.dumps(cases,indent=2)+'\n')
  if engine=='native':
   ids={}
   text=(d/'native.stderr').read_text()
   text=re.sub(r'\[unique_id "([^"]+)"\]',lambda m:'[unique_id "'+ids.setdefault(m[1],f'tx-{len(ids)+1}')+'"]',text)
   (d/'native.normalized.stderr').write_text(text)
 for engine in ['rust-before','rust-after']:
  if engine not in records:continue
  for c,n in records['native'].items():
   rust=records[engine][c]
   ids=lambda x:[m['id'] for m in x]
   focus=lambda x:[m for m in x['messages'] if m['id'] in [780205,780207,780244,780246]]
   controls=lambda x:[m for m in x['messages'] if m['id'] not in [780205,780207,780244,780246]]
   row={'variant':v,'engine':engine,'case':c,'native_count':len(n['messages']),'rust_count':len(rust['messages']),'all_messages_equal':n['messages']==rust['messages'],'controls_equal':controls(n)==controls(rust),'selection_equal':focus(n)==focus(rust),'native_selection':focus(n),'rust_selection':focus(rust)}
   summary.append(row)
(r/'comparison.json').write_text(json.dumps(summary,indent=2)+'\n')
for e in ['rust-before','rust-after']:
 rows=[x for x in summary if x['engine']==e]
 if rows: print(e,'paired',len(rows),'all-message equal',sum(x['all_messages_equal'] for x in rows),'controls equal',sum(x['controls_equal'] for x in rows),'selection equal',sum(x['selection_equal'] for x in rows))
