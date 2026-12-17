import tarfile,pathlib,json,hashlib
out=[]
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as t:
 for m in t:
  rel='/'.join(m.name.split('/')[1:]);p=pathlib.Path('/opt/modsecurity-3.0.17')/rel
  if m.isfile() and rel.startswith(('src/','headers/')) and p.suffix in ['.cc','.cpp','.c','.h']:
   a=t.extractfile(m).read();b=p.read_bytes() if p.exists() else b''
   out.append({'path':rel,'matches':a==b,'sha256':hashlib.sha256(a).hexdigest()})
pathlib.Path(__file__).with_name('native-source-check.json').write_text(json.dumps(out,indent=2)+'\n')
print('official archive project source files checked',len(out),'mismatches',sum(not x['matches'] for x in out))
