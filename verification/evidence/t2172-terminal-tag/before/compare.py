import json
from pathlib import Path
root=Path(__file__).resolve().parent
def read(name):
 rows={};r=None
 for line in (root/(name+'.raw')).read_text().splitlines():
  v=line.split('\t')
  if v[0]=='CASE':
   key=Path(v[1]).name+'/'+v[2];r={'messages':[],'tags':[]};rows[key]=r
  elif v[0]=='LOAD':r['accepted']=v[1] not in ['ERR','-1'];r['load_raw']=v[1]
  elif v[0]=='MSG':r['messages'].append(v[1:])
  elif v[0]=='TAG':r['tags'].append(v[1:])
  elif v[0] in ['HEADERS_RETURN','URI_RETURN','COUNT','ERROR']:r[v[0]]=v[1:]
 (root/(name+'.normalized.json')).write_text(json.dumps(rows,indent=2)+'\n')
 return rows
n=read('native');r=read('rust')
comparison=[]
for key,a in n.items():
 b=r[key]
 comparison.append({'case':key,'acceptance_equal':a['accepted']==b['accepted'],'messages_equal':a['messages']==b['messages'],'tag_bytes_equal':a['tags']==b['tags'],'native_tags':a['tags'],'rust_tags':b['tags']})
(root/'comparison.json').write_text(json.dumps(comparison,indent=2)+'\n')
print(json.dumps({'paired_cases':len(comparison),'tag_mismatches':[c['case'] for c in comparison if not c['tag_bytes_equal']],'rust_ordered_open_rejections':[k for k,v in r.items() if k.endswith('/ordered') and not v['accepted']]},indent=2))
# Assertions validate the measurement controls, not universal compatibility.
assert len(n)==8 and len(r)==16
assert [c['case'] for c in comparison if not c['tag_bytes_equal']]==['crlf-open/include']
assert all(c['acceptance_equal'] and c['messages_equal'] for c in comparison)
print('measurement controls: PASS; compatibility assertion for CRLF Include tag bytes: FAIL')
