#!/bin/bash
set -u
ROOT=$(cd "$(dirname "$0")" && pwd)
{
 date -u; uname -a; rustc -Vv; cargo -V; g++ --version | head -1
 pkg-config --modversion --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
 env | sort | grep -E '^(CARGO|RUST|CC=|CXX=|LD_LIBRARY_PATH|PKG_CONFIG|LANG=|LC_)'
 ldd "$ROOT/native"
} > "$ROOT/raw/environment.txt" 2>&1
cp /opt/modsecurity-3.0.17/LICENSE "$ROOT/raw/native-LICENSE.txt"
[ ! -f /opt/modsecurity-3.0.17/SECURITY.md ] || cp /opt/modsecurity-3.0.17/SECURITY.md "$ROOT/raw/native-SECURITY.md"
grep -inE 'CVE-|security|advis' /opt/modsecurity-3.0.17/CHANGES* > "$ROOT/raw/published-advisory-notices.txt" || true
(cd "$ROOT/post"; cargo metadata --locked --format-version 1) > "$ROOT/raw/cargo-metadata.json" 2> "$ROOT/raw/cargo-metadata.err"
python - "$ROOT" <<'PY'
import tarfile,hashlib,pathlib,sys,json
p=pathlib.Path(sys.argv[1]);t=tarfile.open('/opt/modsecurity-v3.0.17.tar.gz');bad=[];n=0
for m in t.getmembers():
 parts=pathlib.PurePosixPath(m.name).parts
 if len(parts)>2 and parts[1]=='src' and m.name.endswith(('.cc','.h')) and m.isfile():
  target=pathlib.Path('/opt/modsecurity-3.0.17').joinpath(*parts[1:]);n+=1
  if t.extractfile(m).read()!=target.read_bytes():bad.append(str(target))
headers={}
for name in ['modsecurity.h','rules_set.h','transaction.h','rule_message.h']:
 a=pathlib.Path('/usr/local/include/modsecurity')/name;b=pathlib.Path('/opt/modsecurity-3.0.17/headers/modsecurity')/name
 headers[name]=a.read_bytes()==b.read_bytes()
(p/'raw/native-source-check.json').write_text(json.dumps({'source_files':n,'differences':bad,'installed_headers_match':headers},indent=2))
m=json.loads((p/'raw/cargo-metadata.json').read_text())
(p/'raw/dependency-sources-licenses.json').write_text(json.dumps([{'name':x['name'],'version':x['version'],'source':x['source'],'license':x['license']} for x in m['packages']],indent=2))
PY
