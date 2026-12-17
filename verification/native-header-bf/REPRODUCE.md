# Reproduction (source only)

Preserve `/tmp/t2205-paired/inputs` exactly across BEFORE/AFTER; `input-sha256.txt` binds them. Sources in `src/` are measured public clients, no archived executable included. On a fresh clean local checkout at a683a0b49b3d601966665d8231bdf4dd13059903:

```
# Extract archive to /tmp/t2205-paired (fixed local sink paths in configs).
# If creating inputs from scratch only: python3 /tmp/t2205-paired/src/make.py
cd /tmp/t2205-paired
sha256sum -c input-sha256.txt
c++ -std=c++17 src/native.cpp $(pkg-config --cflags --libs modsecurity) -o native
# Native run.py skips already observed cases. For a new rerun preserve archived raw,
# then use an empty raw directory before running.
python3 src/run.py native /tmp/t2205-paired/native
# Clean source clone expected at /tmp/t2205-paired/before-src; assert endpoint first.
test "$(git -C before-src rev-parse HEAD)" = a683a0b49b3d601966665d8231bdf4dd13059903
cp src/rust.rs before-src/crates/modsec/examples/pair2205.rs
cargo build --locked -p modsec --example pair2205 --manifest-path before-src/Cargo.toml
python3 src/run.py before /tmp/t2205-paired/before-src/target/debug/examples/pair2205
python3 src/compare.py before
```

AFTER uses same `src/rust.rs` and unchanged physical inputs with separately compiled clean clone of the author-requested exact production checkpoint; invoke run.py after <binary>, compare.py after. Native/BEFORE records retain original endpoint/time, not relabeled as AFTER executions.
