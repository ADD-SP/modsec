#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
{
 printf 'UTC='; date -u +%Y-%m-%dT%H:%M:%SZ
 uname -srm
 printf 'LANG=%s\nLC_ALL=%s\nTZ=%s\n' "${LANG-<unset>}" "${LC_ALL-<unset>}" "${TZ-<unset>}"
 c++ --version | head -1
 pkg-config --modversion modsecurity
 pkg-config --variable=prefix modsecurity
 pkg-config --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3.0.17
 ldd native
 grep -E '^#(define|undef) (WITH_|HAVE_(CURL|LIBXML|LMDB|YAJL|PCRE)|MODSECURITY_|PACKAGE_VERSION)' /opt/modsecurity-3.0.17/src/config.h || true
} > environment.txt
python3 - <<'PY' > source-license-advisories.txt
import hashlib,re,tarfile
from pathlib import Path
root=Path('/opt/modsecurity-3.0.17')
print('Reference release: v3.0.17; local archive provenance per mission Appendix A.')
print('Local reference license: Apache-2.0; LICENSE starts:',(root/'LICENSE').read_text().splitlines()[0])
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as tar:
 for suffix in ('src/rule_with_operator.cc','src/rule_with_actions.cc','src/transaction.cc','src/operators/str_eq.cc','src/run_time_string.cc','headers/modsecurity/transaction.h','LICENSE','CHANGES'):
  matches=[m for m in tar.getmembers() if m.name.split('/',1)[-1]==suffix]
  assert len(matches)==1,(suffix,len(matches))
  data=tar.extractfile(matches[0]).read(); local=(root/suffix).read_bytes()
  assert data==local,suffix
  print('Unmodified archive member',suffix,hashlib.sha256(data).hexdigest())
print('Offline published advisory identifier check: local release CHANGES only; not a claim of current remote advisory completeness. No network, advisory reproduction, security testing or production dependency added.')
print('\n'.join(sorted(set(re.findall(r'(?:GHSA-[a-z0-9-]+|CVE-\d{4}-\d+)',(root/'CHANGES').read_text())))))
print('No Rust dependency, lockfile or production FFI change; Rust release-age checks are not applicable to this measurement bundle.')
PY
