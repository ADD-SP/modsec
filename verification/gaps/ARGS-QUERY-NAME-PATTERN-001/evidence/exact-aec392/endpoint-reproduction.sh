#!/bin/sh
set -eu
E=/tmp/t2122-evidence
for label in before after; do git clone --quiet --shared --no-checkout /workspace /tmp/t2122-$label; done
git -C /tmp/t2122-before checkout --quiet --detach 2fc5c691b0d437336dee5658642154927083d941
git -C /tmp/t2122-after checkout --quiet --detach aec392ac6d29ef78ee00c3ef1b67f765875496de
test "$(git -C /tmp/t2122-before rev-parse HEAD)" = 2fc5c691b0d437336dee5658642154927083d941
test "$(git -C /tmp/t2122-after rev-parse HEAD)" = aec392ac6d29ef78ee00c3ef1b67f765875496de
python3 - <<'IDENTITY'
from pathlib import Path
import json,hashlib
p=Path('/tmp/t2122-evidence')
fs=[p/'inputs.json',p/'client.rs',p/'native.cpp',*(p/'fixtures').glob('*.conf')]
a=[]
for f in sorted(fs):
 s=f.stat();a.append(dict(path=str(f),inode=s.st_ino,device=s.st_dev,sha256=hashlib.sha256(f.read_bytes()).hexdigest()))
(p/'endpoint-input-start.json').write_text(json.dumps(a,indent=2)+'\n')
IDENTITY
for label in before after; do
 cp "$E/client.rs" /tmp/t2122-$label/crates/modsec/examples/t2122_pair.rs
 cargo build --locked -p modsec --example t2122_pair --manifest-path /tmp/t2122-$label/Cargo.toml > "$E/endpoint-$label-build.log" 2>&1
done
c++ -std=c++17 "$E/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2122-native > "$E/endpoint-native-build.log" 2>&1
python3 "$E/run.py" endpoint-before /tmp/t2122-before/target/debug/examples/t2122_pair /tmp/t2122-native > "$E/endpoint-before-summary.txt"
python3 "$E/run.py" endpoint-after /tmp/t2122-after/target/debug/examples/t2122_pair /tmp/t2122-native > "$E/endpoint-after-summary.txt"

