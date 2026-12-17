#!/bin/bash
set -euo pipefail
p=$(cd "$(dirname "$0")" && pwd)
: "${SOURCE:?SOURCE must name a source repository containing the measured revision}"
revision=${REVISION:-34482c9ce239322e5d5be15df22922aa3a923cb2}
ep=${ENDPOINT:-before}
clone="$p/reproduction-$ep"
git clone --shared --no-checkout "$SOURCE" "$clone"
git -C "$clone" checkout --detach "$revision"
test "$(git -C "$clone" rev-parse HEAD)" = "$revision"
test -z "$(git -C "$clone" status --porcelain)"
mkdir -p "$clone/crates/modsec/examples"
cp "$p/client.rs" "$clone/crates/modsec/examples/pair2299.rs"
c++ -std=c++17 "$p/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$p/native"
(cd "$clone"; RUSTFLAGS='-D warnings' CARGO_TARGET_DIR="$p/reproduction-target" cargo build --locked -p modsec --example pair2299)
bash "$p/run.sh" "$ep" "$p/reproduction-target/debug/examples/pair2299"
python3 "$p/compare.py" "$ep" > "$p/$ep.summary.txt"
python3 "$p/assert_observations.py" "$ep" > "$p/$ep.assertions.txt"
