#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
d=verification/gaps/BASE64-NUL-PREFIX-001
out=${1:-/tmp/base64-nul-prefix}
mkdir -p "$out"
{
git rev-parse HEAD
rustc -Vv
cargo -V
pkg-config --modversion modsecurity
pkg-config --modversion mbedtls 2>/dev/null || true
sha256sum /opt/modsecurity-v3.0.17.tar.gz
sha256sum Cargo.lock /opt/modsecurity-3.0.17/src/utils/base64.cc /opt/modsecurity-3.0.17/src/actions/transformations/base64_decode.cc
} > "$out/environment.txt"
c++ -std=c++17 -I/opt/modsecurity-3.0.17 -I/opt/modsecurity-3.0.17/headers "$d/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native"
"$out/native" < "$d/inputs.tsv" > "$out/native.tsv" 2> "$out/native.stderr"
cargo build -p modsec --locked
# cargo metadata identifies the inherited target directory; do not override it.
target=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
rustc --edition 2024 "$d/rust.rs" -L "dependency=$target/debug/deps" --extern "modsec=$target/debug/libmodsec.rlib" -o "$out/rust"
"$out/rust" < "$d/inputs.tsv" > "$out/rust.tsv" 2> "$out/rust.stderr"
python3 - "$out" <<'PY'
import sys
from pathlib import Path
p=Path(sys.argv[1]); native=[s.split('\t') for s in (p/'native.tsv').read_text().splitlines()]; rust=[s.split('\t') for s in (p/'rust.tsv').read_text().splitlines()]
assert len(native)==len(rust)==20
for n,r in zip(native,rust):
 assert n[:5]==r[:5],(n,r)
 for ni,ri in zip(n[6:],r[5:]):
  fields=ni.split(':'); denied=fields[4]=='1'
  assert denied==('Deny' in ri),(n,r)
  if denied: assert fields[5]=='409' and 'status: 409, rule_id: 27901' in ri,(n,r)
print('20 component byte/length pairs and 40 transaction chain outcomes agree')
PY
