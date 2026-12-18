#!/usr/bin/env bash
# Required clean check: isolated artifacts and no shared compiler cache. Cargo
# flags remain inherited. Does not delete or modify the warmed workspace target.
set -euo pipefail
out=${1:?supply a new absolute output directory}
mkdir -p "$out"
export CARGO_TARGET_DIR="$out/target"
export RUSTC_WRAPPER=
{
  git rev-parse HEAD
  rustc -Vv
  cargo -V
  cargo +nightly fmt --version
  pkg-config --modversion modsecurity
  pkg-config --cflags --libs modsecurity
  sha256sum /opt/modsecurity-v3.0.17.tar.gz
  env | sort | grep -E '^(CARGO|RUST|TZ|LC_|LANG)'
} > "$out/environment.txt"
cargo build -p modsec --lib --locked --offline
cargo test -p modsec --lib --locked --offline
cargo test -p modsec --test audit_harness --locked --offline
cargo test -p modsec --doc --locked --offline
cargo run -p modsec --example three_transactions --locked --offline
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked --offline -- -D warnings
probe=verification/audit-index-init-recheck
c++ -std=c++17 -Wall -Wextra -Werror "$probe/reference.cc" $(pkg-config --cflags --libs modsecurity) -o "$out/reference"
c++ -std=c++17 "$probe/archived-reference.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/archived-reference"
rustc --edition=2024 -D warnings "$probe/client.rs" --extern modsec="$out/target/debug/libmodsec.rlib" -L dependency="$out/target/debug/deps" -o "$out/client"
python3 "$probe/run.py" "$out/paired" "$out/reference" "$out/client"
python3 "$probe/check.py" "$out/paired"
python3 "$probe/replay-archived.py" "$out/archived-replay" "$out/archived-reference"
