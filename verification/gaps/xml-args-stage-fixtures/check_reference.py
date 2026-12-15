import tarfile,hashlib,pathlib
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as t:
 checked=0; mismatches=[]; installed=0; im=[]
 for m in t:
  rel='/'.join(m.name.split('/')[1:])
  if not m.isfile() or not rel.endswith(('.cc','.h','.hh','.y','.ll','.yy')): continue
  p=pathlib.Path('/opt/modsecurity-3.0.17')/rel
  if p.is_file():
   data=t.extractfile(m).read(); checked+=1
   if p.read_bytes()!=data:mismatches.append(rel)
   if rel.startswith('headers/modsecurity/'):
    ip=pathlib.Path('/usr/local/include')/rel[len('headers/'):]
    if ip.is_file():
     installed+=1
     if ip.read_bytes()!=data:im.append(rel)
 print('Reference source files checked against canonical archive:',checked)
 print('Reference source mismatches:',mismatches)
 print('Installed public headers checked:',installed)
 print('Installed public header mismatches:',im)
a=pathlib.Path('/usr/local/lib/libmodsecurity.so.3.0.17').read_bytes()
b=pathlib.Path('/opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3.0.17').read_bytes()
print('Installed library equals reference built library:',a==b)
print('Installed library SHA256:',hashlib.sha256(a).hexdigest())
