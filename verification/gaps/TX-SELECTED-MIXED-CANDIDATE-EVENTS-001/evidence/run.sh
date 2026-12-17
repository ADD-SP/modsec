#!/bin/bash
set -euo pipefail
root=/tmp/paired2057
mkdir -p "$root/results"
{ rustc --version; cargo --version; g++ --version | head -1; pkg-config --modversion modsecurity; pkg-config --variable=prefix modsecurity; sha256sum /opt/modsecurity-v3.0.17.tar.gz; } > "$root/versions.txt"
g++ -std=c++17 -Wall -Wextra -Werror "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$root/native" > "$root/native-build.log" 2>&1
for side in pre post; do
 cd "$root/$side"
 expected=9a5ce761285a5c3aaa784096008d2a3de7e8cc4e
 if [[ "$side" = post ]]; then expected=d8cae41c589cbabd4c8ca4abb543a5bda30a27cf; fi
 test "$(git rev-parse HEAD)" = "$expected"
 git rev-parse HEAD > "$root/$side-revision.txt"
 sha256sum Cargo.lock > "$root/$side-lock.txt"
 cp "$root/client.rs" crates/modsec/examples/t2057_pair.rs
 git status --porcelain > "$root/$side-status-after.txt"
 CARGO_TARGET_DIR="$root/$side-target" cargo build --locked -p modsec --example t2057_pair > "$root/$side-build.log" 2>&1
 for file in "$root"/*.conf; do
  name=$(basename "$file" .conf)
  methods='POMELO YUZU POMELO'
  if [[ "$name" = original ]]; then methods='RAMBUTAN SALAK RAMBUTAN'; fi
  if [[ "$name" = three_* ]]; then methods='CITRON UGLI CITRON'; fi
  "$root/$side-target/debug/examples/t2057_pair" "$file" $methods > "$root/results/$name.$side.out" 2> "$root/results/$name.$side.err"
  if [[ "$side" = pre ]]; then "$root/native" "$file" $methods > "$root/results/$name.native.out" 2> "$root/results/$name.native.err"; fi
 done
 echo "$side completed"
done
