#!/bin/bash
# Run from a repository containing both pinned commits. Uses /tmp/t1673.
set -eu
SOURCE=$(pwd)
E=$(cd "$(dirname "$0")";pwd)
mkdir -p /tmp/t1673
if [ "$E" != /tmp/t1673/evidence ]; then cp -a "$E" /tmp/t1673/evidence; fi
git -C "$SOURCE" merge-base --is-ancestor 6c277fb9a71819e3cc820b8a91dbf206b28a1928 c2cffc6ecb638ebd45d2177afcf9ea446f4c385a
git -C "$SOURCE" worktree add --detach /tmp/t1673/before 6c277fb9a71819e3cc820b8a91dbf206b28a1928
git -C "$SOURCE" worktree add --detach /tmp/t1673/after c2cffc6ecb638ebd45d2177afcf9ea446f4c385a
for side in before after; do cp /tmp/t1673/evidence/probe.rs "/tmp/t1673/$side/crates/modsec/examples/t1673_pair.rs"; done
/tmp/t1673/evidence/run.sh
cd /tmp/t1673/after
CARGO_TARGET_DIR=/tmp/t1673/target-after cargo run --locked -p modsec --example t1673_pair -- /tmp/t1673/evidence/alias-case >/tmp/t1673/evidence/alias-case/after.stdout 2>/tmp/t1673/evidence/alias-case/after.stderr
/tmp/t1673/native /tmp/t1673/evidence/alias-case >/tmp/t1673/evidence/alias-case/native.stdout 2>/tmp/t1673/evidence/alias-case/native.stderr
CARGO_TARGET_DIR=/tmp/t1673/target-after cargo test --locked -p modsec --doc >/tmp/t1673/evidence/rustdoc-all.stdout 2>/tmp/t1673/evidence/rustdoc-all.stderr
python3 /tmp/t1673/evidence/normalize.py
