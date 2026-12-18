#!/usr/bin/env bash
# Independent logs/statuses: no failed check can be hidden by a later success.
set -uo pipefail
out=/tmp/geo-acceptance
mkdir -p "$out"
failed=0
run() {
  local name=$1; shift
  "$@" >"$out/$name.log" 2>&1
  local rc=$?
  printf '%s %s\n' "$name" "$rc" | tee -a "$out/status.txt"
  if [ "$rc" -ne 0 ]; then failed=1; fi
}
git rev-parse HEAD >"$out/revision.txt"
run lib cargo test -p modsec --lib --locked --offline
run labels cargo test -p modsec --test label_semantics --locked --offline
run phase1 cargo test -p modsec --test phase1 --locked --offline
run docs cargo test -p modsec --doc --locked --offline
run example cargo run -p modsec --example three_transactions --locked --offline
run fmt cargo +nightly fmt --all -- --check
run clippy cargo clippy -p modsec --all-targets --locked --offline -- -D warnings
run paired bash verification/geo-pattern-count/reproduce.sh "$out/paired"
run previous-selectors bash verification/geo-selectors/reproduce.sh "$out/previous-selectors"
run previous-configured bash verification/geo-configured/reproduce.sh "$out/previous-configured"
run coverage cargo llvm-cov -p modsec --test label_semantics --locked --offline --summary-only --output-path "$out/coverage.txt" -- geo_lookup
# Required clean locked affected build: isolated target plus disabled sccache.
# Preserve the warmed target and all inherited target/linker/Rust flags.
run clean-build env SCCACHE_DISABLE=1 CARGO_TARGET_DIR=/tmp/geo-clean-target cargo build -p modsec --all-targets --locked --offline
rustc --version >"$out/versions.txt"
cargo +nightly fmt --version >>"$out/versions.txt"
cargo llvm-cov --version >>"$out/versions.txt"
tar czf /tmp/geo-acceptance.tar.gz -C /tmp geo-acceptance
exit "$failed"
