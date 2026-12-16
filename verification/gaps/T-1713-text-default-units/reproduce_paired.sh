#!/usr/bin/env bash
set -euo pipefail
# Invoke in a disposable extracted copy; outputs overwritten, no repository edits.
repo=$(realpath "${1:?pass a Git checkout containing both recorded revisions}")
cd "$(dirname "$0")"
scratch=$(mktemp -d /tmp/fruit-paired.XXXXXX)
trap 'rm -rf "$scratch"' EXIT
mkdir -p rust-raw
for rev in old new; do
 if [[ $rev == old ]]; then sha=443e711a08a35476acbd0d7b62dc618a00df8c2e; else sha=8e6908278cbb2750bbe20342241d6004af7ca7f8; fi
 mkdir -p "$scratch/$rev"
 git -C "$repo" archive "$sha" | tar xf - -C "$scratch/$rev"
 mkdir -p "$scratch/$rev/crates/modsec/examples"
 if [[ $rev == old ]]; then
  sed 's/COMPOSED_CALL/return Err("composed API absent in prior revision".into())/' rust_client.rs > "$scratch/$rev/crates/modsec/examples/fruit_measure.rs"
 else
  sed 's/COMPOSED_CALL/Engine.load_method_sources_composed(\&sources)/' rust_client.rs > "$scratch/$rev/crates/modsec/examples/fruit_measure.rs"
 fi
 (cd "$scratch/$rev"; CARGO_TARGET_DIR="$scratch/target-$rev" RUSTFLAGS='-D warnings' cargo build --locked --offline -p modsec --example fruit_measure) > "rust-raw/build_$rev.txt" 2>&1
 export "FRUIT_${rev^^}=$scratch/target-$rev/debug/examples/fruit_measure"
done
g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o "$scratch/native"
export FRUIT_NATIVE="$scratch/native"
# New clean reproduction runs ALL native fixtures, not the prior-control reuse.
rm -f raw/*.txt get-scope/raw/*.txt
python3 paired_run.py > rust-raw/run.txt
mkdir -p get-scope/fixtures get-scope/raw get-scope/rust-raw
python3 - <<'PY'
from pathlib import Path
for f in Path('fixtures').glob('*.conf'):
 Path('get-scope/fixtures',f.name).write_bytes(f.read_bytes().replace(b'ARGS:fruit',b'ARGS_GET:fruit'))
PY
cp paired_run.py get-scope/paired_run.py
(cd get-scope; python3 paired_run.py > rust-raw/run.txt)
python3 compare_paired.py > paired-assertions.txt
cat paired-assertions.txt
