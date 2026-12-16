#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
{
 date -u '+%Y-%m-%dT%H:%M:%SZ'
 uname -srm
 c++ --version | head -1
 pkg-config --modversion modsecurity
 pkg-config --cflags --libs modsecurity
 /opt/modsecurity-3.0.17/config.status --config
 sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3.0.17
 printf '\nInstalled pkg-config metadata:\n'
 cat /usr/local/lib/pkgconfig/modsecurity.pc
 printf '\nAllowlisted build summary (recorded upstream build label may precede runtime release label):\n'
 sed -n '/^ModSecurity - /,$p' /opt/modsecurity-3.0.17/configure.log
 printf '\nNative source and installed-header comparison against pinned official release archive:\n'
 python3 - <<'PY'
import hashlib, pathlib, tarfile
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as t:
 for name in ['src/rules_set.cc','src/rules_set_properties.cc','src/transaction.cc','headers/modsecurity/rules_set.h','headers/modsecurity/rule_message.h']:
  src=pathlib.Path('/opt/modsecurity-3.0.17')/name
  try: original=t.extractfile('modsecurity-v3.0.17/'+name).read()
  except KeyError: continue
  print(name, 'archive_sha256='+hashlib.sha256(original).hexdigest(), 'local_identical='+str(src.read_bytes()==original))
  if name.startswith('headers/'):
   installed=pathlib.Path('/usr/local/include')/name.removeprefix('headers/')
   print(str(installed), 'archive_identical='+str(installed.read_bytes()==original))
PY
 printf '\nOffline license/source/advisory metadata review:\n'
 head -4 /opt/modsecurity-3.0.17/LICENSE
 sha256sum /opt/modsecurity-3.0.17/LICENSE /opt/modsecurity-3.0.17/SECURITY.md /opt/modsecurity-3.0.17/CHANGES
 python3 - <<'PY'
import re
s=open('/opt/modsecurity-3.0.17/CHANGES').read().split('v3.0.16 -')[0]
print('Official release CHANGES lists these advisory identifiers as fixed in v3.0.17 (metadata only; no reproduction):')
print(', '.join(re.findall(r'GHSA-[a-z0-9-]+',s)))
print('SECURITY.md read for supported upstream release branches. No online freshness check performed; no external network use.')
PY
} > environment.txt 2>environment.stderr
