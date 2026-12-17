from pathlib import Path
import tarfile,hashlib,subprocess,json
p=Path(__file__).resolve().parent
h=lambda b:hashlib.sha256(b).hexdigest()
archive=Path('/opt/modsecurity-v3.0.17.tar.gz')
assert h(archive.read_bytes())=='f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50'
n=0
with tarfile.open(archive) as t:
 for m in t:
  parts=m.name.split('/')
  rel='/'.join(parts[1:])
  if m.isfile() and rel.startswith(('src/','headers/')) and rel.endswith(('.cc','.cpp','.c','.h')):
   source=Path('/opt/modsecurity-3.0.17')/rel
   assert source.read_bytes()==t.extractfile(m).read(),rel
   n+=1
installed=Path('/usr/local/lib/libmodsecurity.so.3.0.17').resolve()
built=Path('/opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3.0.17').resolve()
assert h(installed.read_bytes())==h(built.read_bytes())
r={'archive_sha256':h(archive.read_bytes()),'matching_source_headers':n,'installed_library':str(installed),'installed_build_library_sha256':h(installed.read_bytes())}
for cmd in ['rustc --version','cargo --version','c++ --version','pkg-config --modversion modsecurity','pkg-config --cflags --libs modsecurity','uname -sm']:
 r[cmd]=subprocess.check_output(cmd,shell=True,text=True).splitlines()[0]
features=Path('/opt/modsecurity-3.0.17/headers/modsecurity/modsecurity.h').read_text()
r['features']=[l for l in features.splitlines() if l.startswith('#define WITH_')]
r['build_settings']={'RUSTFLAGS':'-D warnings','CARGO_TARGET_DIR':'/tmp/t2250-target-5325','native':'c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity)','configuration':'HTTP/1.1; Content-Type application/x-www-form-urlencoded; status 200 response no body/headers; audit disabled; no connection or intervention APIs'}
(p/'provenance.json').write_text(json.dumps(r,indent=2)+'\n')
print(json.dumps(r))
