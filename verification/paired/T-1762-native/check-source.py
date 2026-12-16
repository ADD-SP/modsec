import tarfile
from pathlib import Path
root=Path('/opt/modsecurity-3.0.17')
n=0;bad=[]
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as tar:
 for m in tar.getmembers():
  rel=m.name.split('/',1)[-1]
  if not m.isfile() or not rel.startswith(('src/','headers/')) or not rel.endswith(('.cc','.h','.hh','.hpp','.c','.ll','.yy')): continue
  n+=1;p=root/rel
  if not p.is_file() or p.read_bytes()!=tar.extractfile(m).read():bad.append(rel)
print(f'Compared {n} archived C/C++/grammar/header files under src/ and headers/.')
print(f'Differences or missing files: {len(bad)}')
for x in bad: print(x)
assert not bad
