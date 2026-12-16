#!/usr/bin/env bash
set -euo pipefail
printf 'UTC '; date -u +'%Y-%m-%dT%H:%M:%SZ'
printf 'OS '; uname -srm
printf 'LANG=%s\nLC_ALL=%s\n' "${LANG-<unset>}" "${LC_ALL-<unset>}"
g++ --version | head -1
python3 --version
pkg-config --modversion modsecurity
pkg-config --variable=prefix modsecurity
pkg-config --cflags --libs modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3.0.17
# Only explicitly allowlisted dependency version/build settings; never dump full env.
grep -E "^(CURL_VERSION|GEOIP_VERSION|LIBXML2_VERSION|LMDB_VERSION|LUA_VERSION|PCRE2_VERSION|PCRE_VERSION|YAJL_VERSION|SSDEEP_VERSION|LIBINJECTION_VERSION|DEFS|CXXFLAGS)=" /opt/modsecurity-3.0.17/config.log
printf '\nLocal upstream changelog advisory identifiers (metadata only, no tests):\n'
grep -nE 'fixed CVE-' /opt/modsecurity-3.0.17/CHANGES
printf '\nLicense identifier:\n'; head -3 /opt/modsecurity-3.0.17/LICENSE
python3 - <<'PY'
import tarfile, pathlib
archive='/opt/modsecurity-v3.0.17.tar.gz'
matched=0; missing=[]; different=[]
with tarfile.open(archive) as tar:
    for member in tar:
        parts=pathlib.PurePosixPath(member.name).parts
        if not member.isfile() or len(parts)<2: continue
        relative=pathlib.Path(*parts[1:])
        if relative.suffix not in ['.cc','.h','.ll','.yy']: continue
        disk=pathlib.Path('/opt/modsecurity-3.0.17')/relative
        if not disk.is_file(): missing.append(str(relative)); continue
        if disk.read_bytes()!=tar.extractfile(member).read(): different.append(str(relative))
        else: matched+=1
print('Published tarball C++/header/lexer/parser source comparison:', matched, 'identical;', 'missing=',missing,'different=',different)
assert not missing and not different
PY
