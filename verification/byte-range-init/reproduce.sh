#!/usr/bin/env bash
set -euo pipefail
out="$(realpath -m "${1:?usage: reproduce.sh OUTPUT_DIRECTORY}")"
mkdir -p "$out"
exec > >(tee "$out/checks.log") 2>&1
set -x
git rev-parse HEAD
rustc --version
cargo --version
pkg-config --modversion modsecurity
sha256sum Cargo.lock /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3
cargo test --offline --locked -p modsec-unit-replay --bin byte-range-admission
cargo build --offline --locked -p modsec-unit-replay --bin byte-range-admission
g++ -std=c++17 -Wall -Wextra -Werror -Wno-unused-parameter \
  -isystem /opt/modsecurity-3.0.17 -isystem /opt/modsecurity-3.0.17/test/common -isystem /usr/local/include \
  verification/byte-range-init/native.cpp /opt/modsecurity-3.0.17/test/common/custom_debug_log.cc \
  -L/usr/local/lib -lmodsecurity -Wl,-rpath,/usr/local/lib -o "$out/native"
python3 verification/byte-range-init/reproduce.py "$out/native" "$PWD/target/debug/byte-range-admission" "$out/observations.json"
/opt/modsecurity-3.0.17/test/.libs/unit_tests /opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests/operators/validateByteRange.json
cargo test --offline --locked -p modsec --test phase1 validate_byte_range
cargo test --offline --locked -p modsec --test phase1 validation_operators_execute_and_preserve_typed_parameter_errors
cargo test --offline --locked -p modsec --test phase1 section_2_1_get_post_get_ruleset_is_transaction_local
cargo test --offline --locked -p modsec-unit-replay
cargo clippy --offline --locked -p modsec-unit-replay --bin byte-range-admission -- -D warnings
cargo +nightly fmt --all -- --check
