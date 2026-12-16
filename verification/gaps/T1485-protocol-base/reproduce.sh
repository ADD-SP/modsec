#!/usr/bin/env bash
# Run from any checkout containing the recorded base commit. No product edits.
set -eu
EVIDENCE=$(cd "$(dirname "$0")" && pwd)
REPO=${1:-/workspace}
BASE=70cf298d8be1ca43b099c1c58a24404cdd14cdef
WORK=$(mktemp -d /tmp/t1485-repro.XXXXXX)
rmdir "$WORK"
git -C "$REPO" worktree add --detach "$WORK" "$BASE"
trap 'git -C "$REPO" worktree remove --force "$WORK"' EXIT
cp "$EVIDENCE/protocol.rs" "$WORK/crates/modsec/examples/t1485_measure.rs"
(cd "$WORK"; cargo run --locked -p modsec --example t1485_measure -- "$EVIDENCE/rules.conf" "$EVIDENCE/labels.tsv") > "$EVIDENCE/rust.stdout" 2> "$EVIDENCE/rust.stderr"
g++ -std=c++17 -Wall -Wextra "$EVIDENCE/protocol.cc" $(pkg-config --cflags --libs modsecurity) -o "$WORK/native" > "$EVIDENCE/cpp-build.stdout" 2> "$EVIDENCE/cpp-build.stderr"
"$WORK/native" "$EVIDENCE/rules.conf" "$EVIDENCE/labels.tsv" > "$EVIDENCE/native.stdout" 2> "$EVIDENCE/native.stderr"
python3 "$EVIDENCE/check_observations.py" > "$EVIDENCE/check.stdout" 2> "$EVIDENCE/check.stderr"
