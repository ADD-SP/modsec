#!/bin/bash
set -eu
cd /workspace
printf 'UTC='; date -u +%FT%TZ
printf 'subject='; git rev-parse HEAD
printf 'base-parent='; git rev-parse HEAD^
printf 'working-tree='; git status --porcelain
sha256sum Cargo.lock /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3
rustc -Vv; cargo -Vv; g++ --version | head -1
pkg-config --modversion modsecurity
pkg-config --cflags --libs modsecurity
printf 'native dynamic linkage:\n'; ldd /tmp/t1657-study/native
printf 'relevant environment:\n'; env | grep -E '^(RUST|CARGO|LD_LIBRARY_PATH|PKG_CONFIG|LANG|LC_)' | sort
printf 'native optional components from installed pkg-config:\n'; cat /usr/local/lib/pkgconfig/modsecurity.pc
printf 'native license:\n'; head -6 /opt/modsecurity-3.0.17/LICENSE
printf 'project license:\n'; grep '^license' Cargo.toml
printf 'dependency source registry counts:\n'; python3 - <<'PY'
import tomllib,collections
x=tomllib.load(open('Cargo.lock','rb'))
print(collections.Counter(y.get('source','workspace') for y in x['package']))
PY
