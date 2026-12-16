#!/usr/bin/env python3
import pathlib,tarfile,hashlib,json
root=pathlib.Path('/opt/modsecurity-3.0.17'); checked=[]; different=[]
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as tar:
 for m in tar:
  rel='/'.join(m.name.split('/')[1:])
  if m.isfile() and (rel.startswith('src/') or rel.startswith('headers/')) and pathlib.Path(rel).suffix in ['.cc','.cpp','.h','.hpp']:
   p=root/rel
   if p.exists():
    same=tar.extractfile(m).read()==p.read_bytes(); checked.append(rel)
    if not same:different.append(rel)
pathlib.Path('/tmp/t1666-response-study/evidence/native-source-provenance.json').write_text(json.dumps({'archive':'/opt/modsecurity-v3.0.17.tar.gz','archive_sha256':hashlib.sha256(pathlib.Path('/opt/modsecurity-v3.0.17.tar.gz').read_bytes()).hexdigest(),'compared_source_files':checked,'different':different},indent=2)+'\n')
assert checked and not different
print('Source archive comparison:',len(checked),'C/C++ source files identical; no instrumentation.')
