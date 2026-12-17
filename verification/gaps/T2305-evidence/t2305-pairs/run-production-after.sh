#!/bin/bash
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
checkout=$1
endpoint=310a2d8089064cf3ad6893f50b26690f8c23d183
out=$root/after
mkdir -p "$out"
test "$(git -C "$checkout" rev-parse HEAD)" = "$endpoint"
test -z "$(git -C "$checkout" status --porcelain)"
git -C "$checkout" rev-parse HEAD > "$out/endpoint.txt"
python3 - "$root" > "$out/input-identity-before.txt" <<'PY'
from pathlib import Path
import sys,hashlib
p=Path(sys.argv[1]); expected={x.split()[1]:x.split()[0] for x in (p/'input-hashes.txt').read_text().splitlines()}
for f in sorted((p/'fixtures').iterdir()):
 h=hashlib.sha256(f.read_bytes()).hexdigest(); assert expected[f.name]==h,f
 s=f.stat(); print(h,f.name,'size='+str(s.st_size),'device='+str(s.st_dev),'inode='+str(s.st_ino))
PY
cp "$root/client.rs" "$checkout/crates/modsec/examples/t2305_pair.rs"
trap 'rm -f "$checkout/crates/modsec/examples/t2305_pair.rs"' EXIT
(cd "$checkout"; cargo build --locked -p modsec --example t2305_pair) > "$out/rust-build.log" 2>&1
for conf in "$root"/fixtures/*.conf; do
 name=$(basename "$conf" .conf)
 "$checkout/target/debug/examples/t2305_pair" "$conf" "$root/fixtures/cases.tsv" > "$out/$name.rust.tsv" 2> "$out/$name.rust.stderr"
 cp "$root/before/$name.native.tsv" "$out/$name.native.tsv"
done
python3 "$root/analyze.py" after > "$out/analysis.log"
sha256sum "$root"/fixtures/* > "$out/input-identity-after.txt"
git -C "$checkout" status --porcelain > "$out/scratch-status-with-client.txt"
