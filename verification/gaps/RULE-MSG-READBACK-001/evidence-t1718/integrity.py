from pathlib import Path
import tarfile,hashlib,json
archive=Path('/opt/modsecurity-v3.0.17.tar.gz')
root=Path('/opt/modsecurity-3.0.17')
checks=[]
with tarfile.open(archive) as t:
 for m in t.getmembers():
  parts=Path(m.name).parts
  if not m.isfile() or len(parts)<2: continue
  rel=Path(*parts[1:])
  if rel.suffix not in ('.cc','.h') or not ('src' in rel.parts or 'headers' in rel.parts):continue
  p=root/rel
  if not p.is_file():continue
  expected=t.extractfile(m).read()
  checks.append(dict(path=str(p),match=p.read_bytes()==expected,sha256=hashlib.sha256(expected).hexdigest()))
for rel in ['modsecurity.h','transaction.h','rules_set.h','rule_message.h','rule_with_actions.h','collection/collection.h','collection/collections.h']:
 a=Path('/usr/local/include/modsecurity')/rel
 b=root/'headers/modsecurity'/rel
 checks.append(dict(path=str(a),source=str(b),match=a.read_bytes()==b.read_bytes(),sha256=hashlib.sha256(a.read_bytes()).hexdigest()))
Path(__file__).with_name('integrity.json').write_text(json.dumps(checks,indent=2)+'\n')
print('checked',len(checks),'mismatches',sum(not x['match'] for x in checks))
assert all(x['match'] for x in checks)
