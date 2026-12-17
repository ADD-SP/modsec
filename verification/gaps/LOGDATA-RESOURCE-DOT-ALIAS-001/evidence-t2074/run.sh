#!/bin/bash
set -u
cd /tmp/dot-study
mkdir -p raw
{ rustc --version; cargo --version; c++ --version | head -1; uname -sm; pkg-config --modversion modsecurity; pkg-config --cflags --libs modsecurity; sha256sum /opt/modsecurity-v3.0.17.tar.gz; } > environment.txt
c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native >raw/build-native.txt 2>&1
echo "native build $?" > statuses.txt
for side in before after; do
 git -C /tmp/dot-$side rev-parse HEAD >>environment.txt
 CARGO_TARGET_DIR=/tmp/target-dot-$side RUSTFLAGS="-D warnings" cargo build --locked --manifest-path /tmp/dot-$side/Cargo.toml -p modsec --lib >raw/build-$side.txt 2>&1
 status=$?; echo "$side build $status" >>statuses.txt
 if [ "$status" = 0 ]; then
 rm -f rust-$side
 mkdir -p consumer-$side/src
 cp client.rs consumer-$side/src/main.rs
 printf '[package]\nname="dot-client-%s"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="/tmp/dot-%s/crates/modsec"}\n' "$side" "$side" >consumer-$side/Cargo.toml
 cp /tmp/dot-$side/Cargo.lock consumer-$side/Cargo.lock
 CARGO_TARGET_DIR=/tmp/consumer-target-$side cargo generate-lockfile --offline --manifest-path consumer-$side/Cargo.toml >raw/lock-$side.txt 2>&1
 CARGO_TARGET_DIR=/tmp/consumer-target-$side RUSTFLAGS="-D warnings" cargo build --locked --manifest-path consumer-$side/Cargo.toml >raw/client-$side.txt 2>&1
 build_status=$?
 if [ "$build_status" = 0 ]; then cp /tmp/consumer-target-$side/debug/dot-client-$side rust-$side; fi
 (exit "$build_status")
 echo "$side client $?" >>statuses.txt
 fi
done
for config in fixtures/*.conf; do
 name=${config##*/};name=${name%.conf}
 for engine in native rust-before rust-after; do
 ./$engine "$PWD/$config" >raw/$engine-$name.txt 2>raw/$engine-$name.stderr
 echo "$engine $name $?" >>statuses.txt
 done
done
sha256sum fixtures/* client.* run.sh setup.py > hashes.txt
cat statuses.txt
