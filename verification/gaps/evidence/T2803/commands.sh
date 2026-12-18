#!/usr/bin/env bash
# Run from repository root. Temporary public-API probes, not a production tool.
set -euo pipefail
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/T2803/native.cpp -o /tmp/t2803-native $(pkg-config --cflags --libs modsecurity)
python3 verification/gaps/evidence/T2803/probe.py
python3 verification/gaps/evidence/T2803/body_probe.py
trap 'rm -f crates/modsec/examples/t2803_probe.rs crates/modsec/examples/t2803_body_probe.rs' EXIT
cp verification/gaps/evidence/T2803/rust.rs crates/modsec/examples/t2803_probe.rs
# body configurations use a distinct, explicitly declared four-byte body.
mapfile -t ordinary < <(find verification/gaps/evidence/T2803 -maxdepth 1 -name '*.conf' ! -name 'body*' | sort)
cargo run -p modsec --locked --example t2803_probe -- "${ordinary[@]}" > verification/gaps/evidence/T2803/rust.stdout
cp verification/gaps/evidence/T2803/body.rs crates/modsec/examples/t2803_body_probe.rs
cargo run -p modsec --locked --example t2803_body_probe -- verification/gaps/evidence/T2803/body*.conf > verification/gaps/evidence/T2803/body.stdout
python3 verification/gaps/evidence/T2803/compare.py > verification/gaps/evidence/T2803/comparison.txt
