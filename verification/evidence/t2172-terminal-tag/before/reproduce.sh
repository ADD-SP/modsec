#!/bin/bash
set -euo pipefail
# Run from a Git checkout containing the exact endpoint, with this evidence directory.
E=$(cd "$(dirname "$0")" && pwd)
W=$(mktemp -d /tmp/fruit1060-repro.XXXXXX)
git cat-file -e e2bebfdd5f6ede0314162d8c9d5afbe1aecbe869^{commit}
mkdir "$W/src"
git archive e2bebfdd5f6ede0314162d8c9d5afbe1aecbe869 | tar -x -C "$W/src"
python3 "$E/materialize.py" "$W/inputs"
c++ -std=c++17 "$E/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$W/native"
"$W/native" "$W/inputs/manifest" > "$W/native.raw" 2>"$W/native.err"
cp "$E/rust.rs" "$W/src/crates/modsec/examples/fruit1060.rs"
(cd "$W/src"; CARGO_NET_OFFLINE=true RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example fruit1060 -- "$W/inputs/manifest") > "$W/rust.raw" 2>"$W/rust-build.log"
cp "$E/compare.py" "$W/"
python3 "$W/compare.py"
echo "Retained outputs: $W"
