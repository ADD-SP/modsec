#!/usr/bin/env bash
set -euo pipefail
# Run from extracted evidence directory. Repo must contain exact objects below.
repo=${1:-/workspace}
root=$(pwd)
head=caf02f8605cb571dab055666b1d4bdb6f5bb808d
parent=ba1600709ab25f44dd7180dbab5ca45e6ce5efbc
mkdir -p rerun/{head,parent,raw}
for side in head parent; do
 revision=$head; [[ $side = parent ]] && revision=$parent
 git -C "$repo" archive "$revision" | tar -x -C "rerun/$side"
 mkdir -p "rerun/client-$side/src"
 cp consumer/src/main.rs "rerun/client-$side/src/main.rs"
 cp consumer/Cargo.lock "rerun/client-$side/Cargo.lock"
 python3 - "$root/rerun/$side/crates/modsec" consumer/Cargo.toml "rerun/client-$side/Cargo.toml" <<'PY'
import sys,pathlib
s=pathlib.Path(sys.argv[2]).read_text().replace('/workspace/crates/modsec',sys.argv[1])
pathlib.Path(sys.argv[3]).write_text(s)
PY
 feature=(); [[ $side = head ]] && feature=(--features replay)
 CARGO_TARGET_DIR="$root/rerun/target-$side" RUSTFLAGS='-D warnings' cargo build --offline --locked --manifest-path "rerun/client-$side/Cargo.toml" "${feature[@]}" >"rerun/raw/$side-build.log" 2>&1
 for fixture in original reduced; do
  "rerun/target-$side/debug/t1648-p4-consumer" "fixtures/$fixture.conf" fixtures >"rerun/raw/$side-$fixture.out" 2>"rerun/raw/$side-$fixture.err"
 done
done
g++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o rerun/native >rerun/raw/native-build.log 2>&1
for fixture in original reduced; do
 rerun/native "fixtures/$fixture.conf" fixtures >"rerun/raw/native-$fixture.out" 2>"rerun/raw/native-$fixture.err"
done
# Compare separately without overwriting the captured raw evidence.
cp compare.py rerun/compare.py
python3 rerun/compare.py | tee rerun/raw/comparison-summary.txt
