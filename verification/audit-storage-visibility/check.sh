#!/usr/bin/env bash
# Run in a clean container, keeping all inherited Cargo flags.
set -euo pipefail
out=${1:?output directory}
mkdir -p "$out"
git rev-parse HEAD > "$out/revision.txt"
cargo build -p modsec --lib --locked --offline > "$out/build.log" 2>&1
cargo test -p modsec --test audit_harness --locked --offline > "$out/audit.log" 2>&1
cargo test -p modsec --lib --locked --offline > "$out/lib.log" 2>&1
cargo test -p modsec --test message_logging --locked --offline > "$out/message.log" 2>&1
cargo test -p modsec --doc --locked --offline > "$out/doc.log" 2>&1
cargo run -p modsec --example three_transactions --locked --offline > "$out/example.log" 2>&1
cargo +nightly fmt --all -- --check > "$out/fmt.log" 2>&1
cargo clippy -p modsec --all-targets --locked --offline -- -D warnings > "$out/clippy.log" 2>&1
c++ -std=c++17 -Wall -Wextra -Werror verification/audit-storage-visibility/reference.cc $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --example audit_index_init_recheck --locked --offline > "$out/client-build.log" 2>&1
target=$(cargo metadata --no-deps --format-version 1 --locked --offline | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
client=$(find "$target" -type f -path '*/examples/audit_index_init_recheck' | head -1)
test -n "$client"
printf '%s\n' "$client" > "$out/client-path.txt"
python3 verification/audit-storage-visibility/run.py "$out/paired" "$out/native" "$client" > "$out/comparison.log" 2>&1
