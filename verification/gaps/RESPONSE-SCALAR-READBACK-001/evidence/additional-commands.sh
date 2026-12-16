# Actual additional commands, run after run.sh:
cp /tmp/t1673/evidence/aliases.rs /tmp/t1673/after/crates/modsec/examples/t1673_aliases.rs
(cd /tmp/t1673/after; CARGO_TARGET_DIR=/tmp/t1673/target-after cargo run --locked -p modsec --example t1673_aliases)
g++ -std=c++17 /tmp/t1673/evidence/aliases.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t1673/aliases
/tmp/t1673/aliases
# This selected ZERO tests, not treated as execution of the intended example:
(cd /tmp/t1673/after; CARGO_TARGET_DIR=/tmp/t1673/target-after cargo test --locked -p modsec --doc 'Transaction::readback')
# Corrected:
(cd /tmp/t1673/after; CARGO_TARGET_DIR=/tmp/t1673/target-after cargo test --locked -p modsec --doc)
# Actual alias semantics, not merely acceptance:
(cd /tmp/t1673/after; CARGO_TARGET_DIR=/tmp/t1673/target-after cargo run --locked -p modsec --example t1673_pair -- /tmp/t1673/evidence/alias-case)
/tmp/t1673/native /tmp/t1673/evidence/alias-case
python3 /tmp/t1673/evidence/normalize.py
