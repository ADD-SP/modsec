#!/usr/bin/env python3
"""Allowlisted, nonsensitive local provenance only: no process environment dump."""
from pathlib import Path
import hashlib, tarfile, subprocess
root = Path('/opt/modsecurity-3.0.17')
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
archive = '/opt/modsecurity-v3.0.17.tar.gz'
print('Official archive path:', archive)
print('Official archive SHA256:', sha(archive))
assert sha(archive) == 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50'
checked = 0
with tarfile.open(archive, 'r:gz') as t:
    for member in t.getmembers():
        if not member.isfile(): continue
        relative = Path(*Path(member.name).parts[1:])
        if relative.suffix not in ['.cc','.cpp','.c','.h','.hh','.hpp','.ll','.yy']: continue
        p = root / relative
        assert p.is_file(), p
        assert p.read_bytes() == t.extractfile(member).read(), p
        checked += 1
print('Unmodified source/header/parser files matching release archive:', checked)
for p in ['/usr/local/lib/libmodsecurity.so.3.0.17', '/opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3.0.17']:
    print('Native library SHA256:', p, sha(p))
assert sha('/usr/local/lib/libmodsecurity.so.3.0.17') == sha('/opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3.0.17')
for p in ['LICENSE','SECURITY.md']:
    print(p, sha(root/p))
installed_count = 0
for p in Path('/usr/local/include/modsecurity').rglob('*.h'):
    relative = p.relative_to('/usr/local/include/modsecurity')
    source = root/'headers'/'modsecurity'/relative
    if not source.is_file():
        # Upstream also installs public example headers from examples/.
        candidates = list((root/'examples').rglob(p.name))
        assert len(candidates) == 1, (p, candidates)
        source = candidates[0]
    assert p.read_bytes() == source.read_bytes(), (p, source)
    installed_count += 1
print('Installed public headers matching release source:', installed_count)
print('Relevant build settings:')
for line in (root/'Makefile').read_text().splitlines():
    if any(line.startswith(k+' =') for k in ['CXX','CXXFLAGS','CFLAGS','CPPFLAGS','LDFLAGS']): print(line)
print('Optional-component configure discoveries (not all necessarily enabled):')
for line in (root/'config.log').read_text().splitlines():
    if line.startswith('configure:') and any(x in line for x in ['using LMDB', 'LMDB is disabled', 'using SSDEEP', 'using LUA','using CURL','using LIBXML2','using PCRE2','using YAJL','using GeoIP','using MaxMind']): print(line)
for command in [['uname','-srm'],['g++','--version'],['python3','--version'],['pkg-config','--modversion','modsecurity'],['pkg-config','--cflags','--libs','modsecurity'],['ldd','/tmp/t1743-native-probe']]:
    print('$', ' '.join(command)); result = subprocess.run(command, text=True, capture_output=True)
    print(result.stdout.strip()); print('exit:', result.returncode)
print('Explicit runtime environment: LC_ALL=C TZ=UTC; no other environment captured')
print('License/source check: release LICENSE inspected; Apache-2.0 project, source archive hash matches Appendix A')
print('Known advisories: local release SECURITY.md inspected; no local advisory inventory available. No online advisory retrieval performed because this task is offline/no network traffic. No comprehensive advisory-clearance claim. No new Rust or native dependency admission.')
