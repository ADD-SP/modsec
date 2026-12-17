from pathlib import Path
import tarfile,hashlib,json
archive=Path('/opt/modsecurity-v3.0.17.tar.gz');root=Path('/opt/modsecurity-3.0.17')
compared=0;different=[]
with tarfile.open(archive) as t:
 for m in t.getmembers():
  parts=Path(m.name).parts
  if not m.isfile() or len(parts)<2:continue
  rel=Path(*parts[1:])
  if rel.parts[0] not in ('src','headers') or rel.suffix not in ('.cc','.cpp','.c','.h','.hh','.hpp','.ll','.yy'):continue
  raw=t.extractfile(m).read();actual=root/rel
  if not actual.exists() or actual.read_bytes()!=raw:different.append(str(rel))
  compared+=1
result={'archive_sha256':hashlib.sha256(archive.read_bytes()).hexdigest(),'source_files_compared':compared,'source_differences':different}
for path in ['/usr/local/lib/libmodsecurity.so.3.0.17','/opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3.0.17']:
 q=Path(path)
 result[path]=hashlib.sha256(q.read_bytes()).hexdigest() if q.exists() else 'absent'
print(json.dumps(result,indent=2))
