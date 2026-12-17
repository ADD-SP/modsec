#!/usr/bin/env bash
# Run from the repository root, using the image's inherited Cargo settings.
set -euo pipefail
out=${1:-/tmp/t2560-reproduction}
mkdir -p "$out"
evidence=verification/gaps/STANDALONE-MULTIMATCH-DELIVERY-001
c++ -std=c++17 "$evidence/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native"
for fixture in public control positive rounds uri uri-control; do
    for mode in observer none; do
        "$out/native" "$evidence/$fixture.conf" "$mode" \
            > "$out/$fixture.native-$mode.out" 2> "$out/$fixture.native-$mode.stderr"
        cmp "$evidence/$fixture.native-$mode.out" "$out/$fixture.native-$mode.out"
    done
done
cargo test -p modsec --test message_logging --locked standalone_round_delivery -- --nocapture \
    > "$out/rust.out" 2> "$out/rust.stderr"
