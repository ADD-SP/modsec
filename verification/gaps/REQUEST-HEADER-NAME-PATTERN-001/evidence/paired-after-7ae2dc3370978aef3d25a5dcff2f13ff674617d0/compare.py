from pathlib import Path
import json,hashlib,re
root=Path(__file__).resolve().parent;p=root/'pairs'
def parse(file):
 cases={};current=None
 for line in file.read_text().splitlines():
  if line.startswith('CASE '):current=line[5:];cases[current]={'messages':[],'returns':[],'reads':[]}
  elif current and line.startswith('MSG '):i,t=line[4:].split(' ',1);cases[current]['messages'].append({'id':int(i),'text':t})
  elif current and (line.startswith('PHASE ') or line.startswith('URI ')):cases[current]['returns'].append(line)
  elif current and line.startswith('READ '):cases[current]['reads'].append(line)
 return cases
rows=[]
for v in ['nested','flat','altered']:
 d=p/v;data={e:parse(d/(e+'.raw')) for e in ['native-production','rust-production','rust-before']}
 for e,x in data.items():(d/(e+'.normalized.json')).write_text(json.dumps(x,indent=2)+'\n')
 for e in ['native','native-production']:
  ids={};s=re.sub(r'\[unique_id "([^\"]+)"\]',lambda m:'[unique_id "'+ids.setdefault(m[1],f'tx-{len(ids)+1}')+'"]',(d/(e+'.stderr')).read_text());(d/(e+'.normalized.stderr')).write_text(s)
 for k,n in data['native-production'].items():
  a=data['rust-production'][k];b=data['rust-before'][k]
  rows.append({'variant':v,'case':k,'before_equal':n['messages']==b['messages'],'after_equal':n['messages']==a['messages'],'native':n,'before':b,'after':a})
controls=lambda x:[m for m in x['messages'] if m['id'] not in [780205,780207,780244,780246]]
contexts=lambda x:[m for m in x['messages'] if m['id'] in [780205,780207]]
checks={'rows':len(rows),'before_equal':sum(x['before_equal'] for x in rows),'after_equal':sum(x['after_equal'] for x in rows),'controls_equal':sum(controls(x['native'])==controls(x['before'])==controls(x['after']) for x in rows),'selected_contexts_equal':sum(contexts(x['native'])==contexts(x['after']) for x in rows),'native_unchanged':{v:(p/v/'native-production.raw').read_bytes()==(p/v/'native.raw').read_bytes() for v in ['nested','flat','altered']},'original_source_input_hashes':{f:hashlib.sha256((p/f).read_bytes()).hexdigest()==h for f,h in json.loads((p/'manifest.json').read_text()).items()}}
(root/'comparison.json').write_text(json.dumps(rows,indent=2)+'\n');(root/'checks.json').write_text(json.dumps(checks,indent=2)+'\n')
print(json.dumps({k:v for k,v in checks.items() if k not in ['original_source_input_hashes']}))
# These are assertions about this preserved measurement, not general compatibility.
assert all(checks['original_source_input_hashes'].values())
assert all(checks['native_unchanged'].values())
assert checks['rows']==27 and checks['before_equal']==6 and checks['after_equal']==27
assert checks['controls_equal']==27 and checks['selected_contexts_equal']==27
