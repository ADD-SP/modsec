#!/bin/bash
set -eu
cd "$(dirname "$0")"
{
 date -u
 uname -a
 cat /etc/os-release
 g++ --version | head -1
 pkg-config --modversion modsecurity
 pkg-config --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3
 ldd ./native
 env | grep -E '^(LD_|LC_|LANG=|PKG_CONFIG)' || true
 /opt/modsecurity-3.0.17/config.status --config
} >environment.txt 2>&1
cp /opt/modsecurity-3.0.17/LICENSE upstream-LICENSE
cp /opt/modsecurity-3.0.17/CHANGES upstream-CHANGES
cp /opt/modsecurity-3.0.17/SECURITY.md upstream-SECURITY.md
# Read-only check of published release notes/advisory references, not a security test.
grep -n -i -E 'CVE-|advis|vulnerab|security' upstream-CHANGES >published-advisory-references.txt || true
python3 - <<'PY'
import tarfile,hashlib
from pathlib import Path
root=Path('/opt/modsecurity-3.0.17')
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as tar,open('source-integrity.txt','w') as out:
 count=0
 for member in tar:
  parts=Path(member.name).parts[1:]
  if not member.isfile() or not parts: continue
  rel=Path(*parts)
  if rel.parts[0] not in ['src','headers']: continue
  # Build-generated files are not in original archive; all shipped src/headers compared.
  orig=tar.extractfile(member).read()
  disk=(root/rel).read_bytes()
  assert orig==disk,str(rel)
  count+=1
 out.write(f'PASS {count} shipped src/headers files byte-identical to required source archive\n')
 for header in ['modsecurity.h','rules_set.h','transaction.h','rule_message.h','rule.h','rule_with_actions.h','rule_with_operator.h']:
  p=root/'headers'/'modsecurity'/header
  installed=Path('/usr/local/include/modsecurity')/header
  assert p.read_bytes()==installed.read_bytes(),header
 out.write('PASS seven public headers used by client match archive source\n')
PY
sha256sum fixtures/*.conf >fixture-hashes.txt
cmp /opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3.0.17 /usr/local/lib/libmodsecurity.so.3.0.17
sha256sum /opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3.0.17 /usr/local/lib/libmodsecurity.so.3.0.17 >>source-integrity.txt
