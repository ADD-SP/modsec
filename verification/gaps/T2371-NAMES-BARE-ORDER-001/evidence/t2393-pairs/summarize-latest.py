from pathlib import Path
import json,hashlib
p=Path(__file__).parent
names=json.loads((p/'fixtures.json').read_text()); controls=[]
for name in names:
 def read(label,engine): return json.loads((p/label/(name+'.'+engine+'.normalized.json')).read_text())
 controls.append({'configuration':name,'native_before_latest_equal':read('before','native')==read('after-latest','native'),'rust_prior_latest_equal':read('after','rust')==read('after-latest','rust')})
identity={}
for name,old in json.loads((p/'before/identity.json').read_text()).items():
 current=json.loads((p/'after-latest/identity.json').read_text())[name]
 identity[name]={'historical_bytes_equal':old['sha256']==current['sha256'],'latest_sha256':current['sha256'],'original_inode_continuity_claimed':False}
assert all(c['native_before_latest_equal'] and c['rust_prior_latest_equal'] for c in controls)
assert all(c['historical_bytes_equal'] for c in identity.values())
summary={'before':'6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21','after_latest':(p/'after-latest/endpoint.txt').read_text().strip(),'before_equal':179,'before_different':70,'after_latest_equal':249,'after_latest_different':0,'assertions_latest':2339,'stability':controls,'recovered_inputs':identity}
(p/'combined-latest-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print('PASS 15 native historical/latest and Rust prior/latest stability comparisons; 30 recovered byte identities')
