#!/usr/bin/env bash
# Run in a fresh assigned checkout. Every fixture and native effect is local.
set -uo pipefail
out=/tmp/t2839-validation
mkdir -p "$out"
exec > >(tee "$out/commands.log") 2>&1
status=0
run() { printf '\nCOMMAND'; printf ' %q' "$@"; printf '\n'; "$@"; local rc=$?; printf 'EXIT %d\n' "$rc"; if ((rc != 0)); then status=1; fi; }
run git rev-parse HEAD
run rustc -Vv
run cargo -V
run pkg-config --modversion modsecurity
printf 'RUSTFLAGS=%s\nCARGO_ENCODED_RUSTFLAGS=%s\n' "${RUSTFLAGS-}" "${CARGO_ENCODED_RUSTFLAGS-}"
run cargo test --workspace --locked
run cargo +nightly fmt --all -- --check
run cargo clippy --workspace --all-targets --locked -- -D warnings
run cargo build -p modsec-reference-regression-replay --locked
run python3 verification/gaps/evidence/T2839/pristine.py
run python3 verification/gaps/evidence/T2839/fixtures.py "$out/inputs"
mv "$out/inputs/selection.json" "$out/selection.json"
# paired.py may return 1 for upstream assertion failures. Retain its unmodified
# verdicts, and keep the bounded host comparison strictly separate.
python3 verification/modsecurity-regression/paired.py "$out/inputs" --selection "$out/selection.json" --rust target/debug/modsec-reference-regression-replay --output "$out/pairs"
pair_rc=$?
printf 'PAIRED_EXIT %d\n' "$pair_rc"
if ((pair_rc > 1)); then status=1; fi
python3 verification/gaps/evidence/T2839/host_compare.py "$out/pairs/results.jsonl" > "$out/host-comparison.json"
host_rc=$?
printf 'HOST_COMPARE_EXIT %d\n' "$host_rc"
if ((host_rc != 0)); then status=1; fi
printf 'CHECK_EXIT %d\n' "$status"
# Sources/frames/raw results/manifest retained; native executables are reproducible.
tar --exclude='native' --exclude='pcre-match' -czf /tmp/t2839-validation.tar.gz -C /tmp t2839-validation
exit "$status"
