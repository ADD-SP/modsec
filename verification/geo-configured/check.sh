#!/usr/bin/env bash
# Preserve warmed target. Separate only the mandated clean build.
set -uo pipefail
out=/tmp/t2793-checks
mkdir -p "$out"
report="$out/status.txt"
git rev-parse HEAD > "$report"
failed=0
run() {
  local name=$1; shift
  printf 'COMMAND %s:' "$name" >> "$report"
  printf ' %q' "$@" >> "$report"
  printf '\n' >> "$report"
  "$@" > "$out/$name.stdout" 2> "$out/$name.stderr"
  local rc=$?
  printf 'RESULT %s %s\n' "$name" "$rc" >> "$report"
  if ((rc != 0)); then failed=1; fi
}
run lib cargo test -p modsec --lib --offline --locked
run affected cargo test -p modsec --test label_semantics --offline --locked
run phase1 cargo test -p modsec --test phase1 --offline --locked
run paired bash verification/geo-configured/reproduce.sh "$out/paired"
run unconfigured bash verification/geo-profile/reproduce.sh
run clean-build env SCCACHE_DISABLE=1 CARGO_TARGET_DIR=/tmp/t2793-clean-target cargo build --workspace --offline --locked
run workspace cargo test --workspace --offline --locked
run clippy cargo clippy -p modsec --all-targets --offline --locked -- -D warnings
run fmt cargo +nightly fmt --all -- --check
run coverage cargo llvm-cov -p modsec --test label_semantics --offline --locked --summary-only -- geo_lookup
cat "$report"
tar czf /tmp/t2793-checks.tar.gz -C /tmp t2793-checks
exit "$failed"
