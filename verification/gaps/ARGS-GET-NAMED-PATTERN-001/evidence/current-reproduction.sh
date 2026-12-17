#!/bin/sh
set -eu
E=/tmp/t2122-evidence
S=2b79416bf3c5491690c2a0bf39d76be7609df5fc
git clone --quiet --shared --no-checkout /workspace /tmp/t2122-current
git -C /tmp/t2122-current checkout --quiet --detach "$S"
test "$(git -C /tmp/t2122-current rev-parse HEAD)" = "$S"
git -C /tmp/t2122-current diff --exit-code
python3 - <<'IDENTITY'
from pathlib import Path
import json,hashlib
p=Path('/tmp/t2122-evidence')
fs=[p/'inputs.json',p/'client.rs',p/'native.cpp',*(p/'fixtures').glob('*.conf')]
a=[]
for f in sorted(fs):
 s=f.stat();a.append(dict(path=str(f),inode=s.st_ino,device=s.st_dev,sha256=hashlib.sha256(f.read_bytes()).hexdigest()))
(p/'current-input-start.json').write_text(json.dumps(a,indent=2)+'\n')
IDENTITY
cp "$E/client.rs" /tmp/t2122-current/crates/modsec/examples/t2122_pair.rs
cargo build --locked -p modsec --example t2122_pair --manifest-path /tmp/t2122-current/Cargo.toml > "$E/current-rust-build.log" 2>&1
c++ -std=c++17 "$E/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2122-native-current > "$E/current-native-build.log" 2>&1
python3 "$E/run.py" current-after /tmp/t2122-current/target/debug/examples/t2122_pair /tmp/t2122-native-current > "$E/current-summary.txt"
{
 git -C /tmp/t2122-current rev-parse HEAD
 git -C /tmp/t2122-current diff --exit-code
 git -C /tmp/t2122-current status --porcelain
 sha256sum /tmp/t2122-current/Cargo.lock /tmp/t2122-current/target/debug/examples/t2122_pair /tmp/t2122-native-current
 rustc --version; cargo --version; c++ --version | head -n 1
 pkg-config --modversion modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
} > "$E/current-identity-versions.txt"
