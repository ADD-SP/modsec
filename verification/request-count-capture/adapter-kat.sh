#!/usr/bin/env bash
# Deliberately reproduce a nondefault Cargo output path for this adapter check.
set -euo pipefail
cd "$(dirname "$0")/../.."
w=${KAT_WORK:-/tmp/t2857-target-kat}
old=$w/redirected/target/debug/combined-probe
[[ ! -e "$old" ]]
CARGO_TARGET_DIR="$w/cargo-output" WORK="$w/redirected" OUT="$w/observations" 
export CARGO_TARGET_DIR WORK OUT
bash verification/request-count-capture/reproduce.sh
[[ ! -e "$old" ]]
client=$(cat "$OUT/client-path.txt")
[[ "$client" == "$CARGO_TARGET_DIR/debug/combined-probe" && -x "$client" ]]
python3 verification/request-count-capture/compare.py "$OUT"
printf 'Adapter known-answer control passed: old assumed executable absent; Cargo-selected executable used\n'
