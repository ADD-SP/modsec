#!/bin/bash
set -euo pipefail
root="$(cd "$(dirname "$0")" && pwd)"
checkout="${1:?path to disposable measured source}"
python3 "$root/generate.py"
{ printf 'measured SHA b0e7270f56bfadb1fc47dbcbf3b95e900dde3892\n'; c++ --version | head -1; cargo --version; rustc --version; pkg-config --modversion modsecurity; pkg-config --cflags --libs modsecurity; sha256sum /opt/modsecurity-v3.0.17.tar.gz; } > "$root/versions.txt"
c++ -std=c++17 "$root/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/override997-reference > "$root/cpp.build.stdout" 2> "$root/cpp.build.stderr"
cp "$root/client.rs" "$checkout/crates/modsec/examples/override997.rs"
cd "$checkout"
/tmp/override997-reference "$root" > "$root/cpp.raw" 2> "$root/cpp.stderr"
cargo run --locked -p modsec --example override997 -- "$root" > "$root/rust.raw" 2> "$root/rust.stderr"
/tmp/override997-reference "$root" > "$root/cpp.repeat.raw" 2> "$root/cpp.repeat.stderr"
cargo run --locked -p modsec --example override997 -- "$root" > "$root/rust.repeat.raw" 2> "$root/rust.repeat.stderr"
cd "$root"
sha256sum client.cpp client.rs generate.py run.sh rules.conf inputs.tsv rule-index.tsv > fixture-sha256.txt
python3 "$root/compare.py"
