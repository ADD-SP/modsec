#!/bin/bash
# Execute with subject checkout at /workspace; no repository source edits.
set -eu
D=$(cd -- "$(dirname -- "$0")" && pwd)
cd /workspace
actual=$(git rev-parse HEAD)
test "$actual" = 5afd092228d45e5870e82b0a757746abb2679a0a
python3 "$D/make_inputs.py"
cargo build -p modsec --locked > "$D/rust-build.stdout" 2> "$D/rust-build.stderr"
echo build=0
# New Cargo artifact layout uses per-crate build/*/out; traditional deps also works.
search=(-L dependency=target/debug/deps)
while IFS= read -r path; do search+=(-L "dependency=$path"); done < <(find /workspace/target/debug/build -type d -name out)
g++ -std=c++17 "$D/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$D/native" > "$D/native-build.stdout" 2> "$D/native-build.stderr"
echo native-client-build=0
for client in rust host; do
 rustc --edition=2024 -D warnings "$D/$client.rs" "${search[@]}" --extern modsec=target/debug/libmodsec.rlib -o "$D/$client" > "$D/$client-client-build.stdout" 2> "$D/$client-client-build.stderr"
 echo "$client-client-build=0"
done
for client in native rust; do
 "$D/$client" "$D/shared.conf" "$D/inputs.tsv" > "$D/$client.stdout" 2> "$D/$client.stderr"
 echo "$client-run=0"
done
"$D/host" > "$D/host.stdout" 2> "$D/host.stderr"
echo host-run=0
# Deliberate load-boundary fixture; must retain its rejection, not swallow it.
"$D/native" "$D/count-target.conf" "$D/inputs.tsv" > "$D/count-target-native.stdout" 2> "$D/count-target-native.stderr"
echo count-target-native-run=0
set +e
"$D/rust" "$D/count-target.conf" "$D/inputs.tsv" > "$D/count-target-rust.stdout" 2> "$D/count-target-rust.stderr"
rc=$?
set -e
printf 'count-target-rust-run=%s (expected existing unsupported load error)\n' "$rc"
test "$rc" = 1
python3 "$D/compare.py" > "$D/comparison.txt"
sha256sum "$D/shared.conf" "$D/count-target.conf" "$D/inputs.tsv" > "$D/shared-files.sha256"
