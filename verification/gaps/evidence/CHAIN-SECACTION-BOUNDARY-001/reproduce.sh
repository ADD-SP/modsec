#!/bin/bash
set -eu
# Run from this archive directory with a local modsec Git checkout containing both commits.
# No network required; Cargo registry packages must already exist as in Appendix A image.
repo=${1:?local modsec Git checkout path required}
cd "$(dirname "$0")"
for rev in before after; do
 sha=ecdea761c411ebf968a507681c99104c39dee391
 if [ "$rev" = after ]; then sha=33ab4f4ec71ce06dc60cf6b48f9c85ab1565016c; fi
 mkdir -p "$rev" rust-raw native-paired-raw
 git -C "$repo" archive "$sha" | tar -x -C "$rev"
 cp consumer/src/main.rs "$rev/crates/modsec/examples/t1722_pair.rs"
 (cd "$rev"; CARGO_TARGET_DIR=/tmp/t1722-target-$rev RUSTFLAGS='-D warnings' cargo build --offline --locked -p modsec --example t1722_pair) > "rust-raw/build-$rev.txt" 2>&1
done
./run-rust.sh
c++ -std=c++17 -Wall -Wextra action-boundary-native/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1722-native-probe > native-paired-raw/build.txt 2>&1
for f in action-boundary-native/fixtures/*.conf; do
 for mode in file text; do
  /tmp/t1722-native-probe "$mode" "$PWD/$f" > "native-paired-raw/$(basename "$f").$mode.txt" 2> "native-paired-raw/$(basename "$f").$mode.stderr"
 done
done
python3 analyze-pair.py > rust-raw/analysis.txt
