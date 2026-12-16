#!/usr/bin/env bash
set -eu
E=$(cd "$(dirname "$0")" && pwd)
{
 date -u; uname -a; rustc -Vv; cargo -V; c++ --version | head -1; pkg-config --modversion --cflags --libs modsecurity
 printf '\nRelevant environment\n'; env | LC_ALL=C sort | grep -E '^(CARGO|RUST|CC=|CXX=|PKG_CONFIG|LD_LIBRARY_PATH|LANG=|LC_|TZ=)' || true
 printf '\nNative dependencies\n'; ldd /tmp/t1674-native
 printf '\nReference archive checksum\n'; sha256sum /opt/modsecurity-v3.0.17.tar.gz
 printf '\nOfficial configured components\n'; grep -E 'WITH_|HAVE_.*(PCRE|XML|YAJL|CURL|GEO|LMDB)' /opt/modsecurity-3.0.17/config.h || true
 printf '\nGit endpoints\n'; for d in /tmp/t1674-before /tmp/t1674-exact; do git -C "$d" rev-parse HEAD; git -C "$d" status --short; done
 git -C /tmp/t1674-exact merge-base --is-ancestor 6c277fb9a71819e3cc820b8a91dbf206b28a1928 ffd7ca134e3187fca7e99137a0346541156cbfda; echo ancestry=0
} > "$E/environment.txt" 2> "$E/environment.stderr"
{
 printf 'Official LICENSE\n'; head -20 /opt/modsecurity-3.0.17/LICENSE
 printf '\nOfficial security policy\n'; cat /opt/modsecurity-3.0.17/SECURITY.md
 printf '\nPublished advisory identifiers from official release notes (offline, not exhaustive/current database audit)\n'; grep -n -E 'CVE-|GHSA-' /opt/modsecurity-3.0.17/CHANGES | head -60
 printf '\nCargo package origin and declared license (locked metadata)\n'
 python3 - <<'PY'
import pathlib,tomllib
p=pathlib.Path('/tmp/t1674-exact');lock=tomllib.loads((p/'Cargo.lock').read_text())
root=pathlib.Path('/usr/local/cargo/registry/src')
for pkg in lock['package']:
 paths=list(root.glob('*/'+pkg['name']+'-'+pkg['version']+'/Cargo.toml'))
 meta=tomllib.loads(paths[0].read_text()).get('package',{}) if paths else {}
 print(pkg['name'],pkg['version'],pkg.get('source','workspace'),meta.get('license','workspace/no local manifest'),meta.get('repository',''),sep='\t')
PY
} > "$E/sources-licenses-advisories.txt"
python3 - <<'PY' > "$E/source-integrity.txt"
import tarfile,pathlib,hashlib
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as t:
 for name in ['src/transaction.cc','src/rule_message.cc','headers/modsecurity/transaction.h','headers/modsecurity/rule_message.h']:
  entries=[x for x in t.getmembers() if x.name.endswith('/'+name)]
  a=t.extractfile(entries[0]).read();b=pathlib.Path('/opt/modsecurity-3.0.17',name).read_bytes()
  print(name,'archive_match',a==b,'sha256',hashlib.sha256(b).hexdigest())
PY
cp /tmp/t1674-exact/Cargo.lock "$E/Cargo.lock"
git -C /tmp/t1674-exact diff 6c277fb9a71819e3cc820b8a91dbf206b28a1928 ffd7ca134e3187fca7e99137a0346541156cbfda -- crates/modsec/src/lib.rs > "$E/exact-product.diff"
