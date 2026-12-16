# Start with /workspace at 5db07e1b7d3923ae5259ce32b420a0d82836f372.
# cd to the extracted evidence directory after the cargo build.
(cd /workspace && cargo build -p modsec --locked) > build.log 2>&1
g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/value-native
# This image stores dependency artifacts in build/*/*/out instead of debug/deps.
mapfile -t deps < <(find /workspace/target/debug/build -type d -name out -printf '%p\n')
args=()
for dep in "${deps[@]}"; do args+=(-L "dependency=$dep" -L "native=$dep"); done
rustc --edition=2024 rust.rs --extern modsec=/workspace/target/debug/libmodsec.rlib "${args[@]}" -o /tmp/value-rust
/tmp/value-native "$PWD/shared.conf" "$PWD/inputs.tsv" > native.raw 2>native.stderr
/tmp/value-rust "$PWD/shared.conf" "$PWD/inputs.tsv" > rust.raw 2>rust.stderr
python3 normalize.py > summary.txt
# Supplementary source/license/advisory checks, no dependency changes:
(cd /workspace && cargo metadata --locked --format-version=1)
(cd /workspace && cargo audit) > advisories-online.log 2>&1
