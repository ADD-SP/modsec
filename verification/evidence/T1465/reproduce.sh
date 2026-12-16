#!/bin/bash
set -euo pipefail
repo="${1:-/workspace}"
head_rev="${2:-$(git -C "$repo" rev-parse HEAD)}"
p="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d /tmp/T1465-reproduce.XXXXXX)"
echo "Scratch sources/builds: $work"
c++ -std=c++17 "$p/native.cpp" $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o "$work/native" >"$p/reproduce-native-build.log" 2>&1
for scope in original keyed; do
 config=shared.conf; [[ "$scope" == keyed ]] && config=keyed.conf
 "$work/native" "$p/$config" "$p/inputs.tsv" >"$p/native.$scope.raw" 2>"$p/native.$scope.stderr"
done
for side in base head; do
 rev=38e515487ca4b04ef35558963c9e7b8d142b89e1
 [[ "$side" == head ]] && rev="$head_rev"
 mkdir "$work/$side"
 git -C "$repo" archive "$rev" | tar -x -C "$work/$side"
 (
 cd "$work/$side"
 cargo build -p modsec --lib --locked >"$p/reproduce-rust-build-$side.log" 2>&1
 target="$(cargo metadata --no-deps --format-version=1 | python3 -c 'import sys,json; print(json.load(sys.stdin)["target_directory"])')"
 paths=()
 while IFS= read -r dir; do paths+=(-L "dependency=$dir"); done < <(find "$target/debug" -type d -name out)
 rustc --edition=2024 "$p/rust.rs" --extern "modsec=$target/debug/libmodsec.rlib" "${paths[@]}" -L "dependency=$target/debug/deps" -o "$work/rust-$side" >"$p/reproduce-client-build-$side.log" 2>&1
 )
 for scope in original keyed; do
  config=shared.conf; [[ "$scope" == keyed ]] && config=keyed.conf
  "$work/rust-$side" "$p/$config" "$p/inputs.tsv" >"$p/$side.$scope.raw" 2>"$p/$side.$scope.stderr"
 done
done
python3 "$p/analyze.py" >"$p/analysis.log"
cat "$p/summary.json"
