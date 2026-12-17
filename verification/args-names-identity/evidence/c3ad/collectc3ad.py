from pathlib import Path
import json,hashlib
p=Path(__file__).resolve().parent
old=json.loads((p/'physical-inputs.before.json').read_text()); new={}
for f,v in old.items():
 b=(p/f).read_bytes(); h=hashlib.sha256(b).hexdigest(); assert h==v['sha256'],f
 s=(p/f).stat(); new[f]={'device':s.st_dev,'inode':s.st_ino,'sha256':h}
(p/'physical-inputs.c3ad.json').write_text(json.dumps(new,indent=2)+'\n')
focused={}
for fixture,base in [('matrix',225000),('altered',226000)]:
 focused[fixture]={}
 for side in ['before','native','after']:
  rows=json.loads((p/f'{fixture}.{side}.normalized.json').read_text())['records']
  focused[fixture][side]=[r for r in rows if r['snapshot']=='final' and r['tx'] in ['upper-mixed-lower','lower-mixed-upper'] and r['rule']-base in [9,12,13,21,24,25,33,36,37,81,84,85,105,108,109,165,168,169]]
(p/'focused-c3ad.json').write_text(json.dumps(focused,indent=2)+'\n')
for x in ['public','matrix','altered']:
 for ext in ['raw','stderr','normalized.json','comparison.json']:
  f=p/f'{x}.after.{ext}'
  if f.exists():(p/f'{x}.afterc3ad.{ext}').write_bytes(f.read_bytes())
print('Original source/input hashes verified; focused observations and explicit endpoint records saved.')
