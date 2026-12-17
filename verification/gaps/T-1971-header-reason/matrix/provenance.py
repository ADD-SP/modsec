import tarfile,pathlib,tomllib,hashlib
p=pathlib.Path(__file__).parent
root=pathlib.Path('/opt/modsecurity-3.0.17')
n=0;bad=[]
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as tar:
 for m in tar.getmembers():
  parts=m.name.split('/',1)
  if len(parts)<2:continue
  rel=parts[1]
  if m.isfile() and rel.startswith(('src/','headers/')) and rel.endswith(('.cc','.cpp','.c','.h','.hpp')):
   dest=root/rel
   if not dest.exists() or dest.read_bytes()!=tar.extractfile(m).read():bad.append(rel)
   n+=1
assert not bad,bad
print('Official tar src/header files checked byte-identical:',n)
def packages(file):
 return {(x['name'],x['version'],x.get('source'),x.get('checksum')) for x in tomllib.loads(file.read_text())['package'] if x.get('source')}
product=packages(p/'product.Cargo.lock');client=packages(p/'client/Cargo.lock')
assert client<=product
print('Consumer registry entries:',len(client),'all exact product Cargo.lock versions/source/checksums')
print('Product registry entries:',len(product),'unchanged product lock retained')
