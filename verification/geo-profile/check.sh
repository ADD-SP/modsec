#!/usr/bin/env bash
# Offline acceptance checks; use a dedicated target dir only for the required
# uncached locked build, preserving the inherited warmed target directory.
set -uo pipefail
mkdir -p /tmp/t2778-checks
report=/tmp/t2778-checks/status.txt
git rev-parse HEAD > "$report"
run() {
    local name=$1; shift
    printf 'COMMAND %s:' "$name" >> "$report"
    printf ' %q' "$@" >> "$report"
    printf '\n' >> "$report"
    "$@" > "/tmp/t2778-checks/$name.stdout" 2> "/tmp/t2778-checks/$name.stderr"
    local rc=$?
    printf 'RESULT %s %s\n' "$name" "$rc" >> "$report"
    if (( rc != 0 )); then failed=1; fi
}
failed=0
run affected cargo test -p modsec --offline --locked --test label_semantics
run phase1 cargo test -p modsec --offline --locked --test phase1
run clean-build env SCCACHE_DISABLE=1 CARGO_TARGET_DIR=/tmp/t2778-clean-target cargo build --workspace --offline --locked
run workspace cargo test --workspace --offline --locked
run clippy cargo clippy -p modsec --all-targets --offline --locked -- -D warnings
run fmt cargo +nightly fmt --all -- --check
cat "$report"
exit "$failed"
