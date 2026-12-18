#!/bin/bash
set -eu
root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"
out="$1"
mkdir -p "$out"
g++ -std=c++17 verification/evidence/T2680-pattern-retained/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2680-native
cp verification/evidence/T2680-pattern-retained/client.rs crates/modsec/examples/t2680_client.rs
trap 'rm -f crates/modsec/examples/t2680_client.rs' EXIT
cargo build -p modsec --example t2680_client --locked
i=0
for fixture in literal pattern original; do
 for query in 'fern_a=pear&fern_b=pear' 'fern_b=pear&fern_a=pear' 'fern_a=fig&fern_b=pear' 'fern_a=pear' 'fern_a=pear&fern_b=pear&willow=pear&willow_c=pear' 'fern_a=pear&fern_a=pear&fern_b=pear' 'fern_a=fig' ''; do
  i=$((i+1))
  rule="verification/evidence/T2680-pattern-retained/inputs/$fixture.conf"
  uri="/grove?$query"
  printf '%s\t%s\t%s\n' "$i" "$rule" "$uri" >> "$out/manifest.tsv"
  /tmp/t2680-native "$rule" "$uri" > "$out/$i.native.txt" 2> "$out/$i.native.version"
  cargo run -q -p modsec --example t2680_client --locked -- "$rule" "$uri" > "$out/$i.rust.txt"
  grep -E '^(callback|retained)' "$out/$i.native.txt" > "$out/$i.native.rows" || true
  grep -E '^(callback|retained)' "$out/$i.rust.txt" > "$out/$i.rust.rows" || true
  diff -u "$out/$i.native.rows" "$out/$i.rust.rows" > "$out/$i.diff" || true
 done
done
