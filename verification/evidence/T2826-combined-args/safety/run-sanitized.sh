#!/usr/bin/env bash
# Isolated local diagnostic configuration; leaves the warmed target untouched.
set -euo pipefail
cd "$(dirname "$0")/../../../.."
git rev-parse HEAD
rustc +nightly --version
cargo +nightly --version
cc --version | head -1
# Extend the inherited target policy, rather than replacing warning/linker flags.
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS:-} -Zsanitizer=address -C link-arg=-lubsan"
export CFLAGS="${CFLAGS:-} -fsanitize=address,undefined -fno-omit-frame-pointer"
export ASAN_OPTIONS=detect_leaks=1:halt_on_error=1
export UBSAN_OPTIONS=halt_on_error=1:print_stacktrace=1
printf 'target flags: %s\nCFLAGS: %s\nASAN_OPTIONS: %s\nUBSAN_OPTIONS: %s\n' "$CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS" "$CFLAGS" "$ASAN_OPTIONS" "$UBSAN_OPTIONS"
# Explicit target keeps build-script/proc-macro hosts outside ASan configuration.
# This separate directory is required for the diagnostic configuration, not a clean.
cargo +nightly test -p modsec --locked --target x86_64-unknown-linux-gnu \
    --target-dir /tmp/t2826-composed-asan --test request_count \
    bare_combined_args_projected_tx_reaches_native_detectors -- --exact \
    arguments::bare_argument_context::bare_combined_args_projected_tx_reaches_native_detectors
