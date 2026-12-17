#!/bin/sh
set -eu
E=/tmp/t2122-evidence
S=5879c2f8ca2e61809d302b0f17fd75a429235ee9
git clone --quiet --shared --no-checkout /workspace /tmp/t2122-integrated
git -C /tmp/t2122-integrated checkout --quiet --detach "$S"
test "$(git -C /tmp/t2122-integrated rev-parse HEAD)" = "$S"
git -C /tmp/t2122-integrated diff --exit-code
python3 - <<'IDENTITY'
from pathlib import Path
import json,hashlib
p=Path('/tmp/t2122-evidence')
fs=[p/'inputs.json',p/'client.rs',p/'native.cpp',*(p/'fixtures').glob('*.conf')]
a=[]
for f in sorted(fs):
 s=f.stat();a.append(dict(path=str(f),inode=s.st_ino,device=s.st_dev,sha256=hashlib.sha256(f.read_bytes()).hexdigest()))
(p/'integrated-input-start.json').write_text(json.dumps(a,indent=2)+'\n')
IDENTITY
cp "$E/client.rs" /tmp/t2122-integrated/crates/modsec/examples/t2122_pair.rs
cargo build --locked -p modsec --example t2122_pair --manifest-path /tmp/t2122-integrated/Cargo.toml > "$E/integrated-rust-build.log" 2>&1
c++ -std=c++17 "$E/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2122-native-integrated > "$E/integrated-native-build.log" 2>&1
python3 "$E/run.py" integrated-after /tmp/t2122-integrated/target/debug/examples/t2122_pair /tmp/t2122-native-integrated > "$E/integrated-summary.txt"
{
 git -C /tmp/t2122-integrated rev-parse HEAD
 git -C /tmp/t2122-integrated diff --exit-code
 git -C /tmp/t2122-integrated status --porcelain
 sha256sum /tmp/t2122-integrated/Cargo.lock /tmp/t2122-integrated/target/debug/examples/t2122_pair /tmp/t2122-native-integrated
 rustc --version; cargo --version; c++ --version | head -n 1
 pkg-config --modversion modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
} > "$E/integrated-identity-versions.txt"
