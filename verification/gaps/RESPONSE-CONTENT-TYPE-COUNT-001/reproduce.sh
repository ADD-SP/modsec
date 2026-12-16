#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
repo=$(realpath "$1")
mkdir -p roots results
for side in before fork fixed; do
 case $side in before) sha=ac487dc9851e27944aab3d2bbeaa6121764b0588;; fork) sha=72bab6bd9634960fc55d3215addbc68616d8e7b7;; fixed) sha=${FIXED_SHA:-}; [ -n "$sha" ] || continue;; esac
 git -C "$repo" worktree add --detach "$PWD/roots/$side" "$sha" >"results/$side-worktree.log" 2>&1
 mkdir -p "clients/$side/src"
 cp clients/main.rs "clients/$side/src/main.rs"
 printf '[package]\nname="media-count-client"\nversion="0.1.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/roots/%s/crates/modsec"}\n' "$PWD" "$side" >"clients/$side/Cargo.toml"
 if [ ! -f "clients/$side/Cargo.lock" ]; then cp clients/before/Cargo.lock "clients/$side/Cargo.lock"; fi
 cargo run --locked --offline --manifest-path "clients/$side/Cargo.toml" -- "$PWD/fixtures" >"results/$side.raw" 2>"results/$side-build.log"
done
c++ -std=c++17 clients/native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o native-client 2>results/native-build.log
./native-client "$PWD/fixtures" >results/native.raw 2>results/native.stderr
python3 summarize.py
