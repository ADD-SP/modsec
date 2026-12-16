import hashlib,json,tarfile
from pathlib import Path
root=Path('/opt/modsecurity-3.0.17')
matched=[];different=[];missing=[]
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as t:
    for m in t.getmembers():
        rel='/'.join(m.name.split('/')[1:])
        if not m.isfile() or not rel.startswith(('src/','headers/')):continue
        if not rel.endswith(('.cc','.h','.hh','.c','.l','.ll','.y','.yy')):continue
        p=root/rel
        if not p.is_file(): missing.append(rel);continue
        a=hashlib.sha256(t.extractfile(m).read()).hexdigest();b=hashlib.sha256(p.read_bytes()).hexdigest()
        (matched if a==b else different).append(rel)
Path('source-comparison.json').write_text(json.dumps({'scope':'Existing source/header files included in official tarball; excludes generated-only files and build products','matched_count':len(matched),'different':different,'missing':missing,'matched':matched},indent=2)+'\n')
print('Matched source/header files:',len(matched),'Different:',len(different),'Missing:',len(missing))
