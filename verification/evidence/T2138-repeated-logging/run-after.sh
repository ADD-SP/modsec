#!/bin/bash
set -eu
export TZ=UTC0 LC_ALL=C
D=/tmp/late2138/evidence
SRC=/tmp/late2138/after
[ "$(git -C "$SRC" rev-parse HEAD)" = bab3ce0fafdbdb1401060e7facf59a99b73656f6 ]
(cd "$SRC"; CARGO_TARGET_DIR=/tmp/late2138/target-after cargo build --locked -p modsec --example late_probe) >"$D/build-after.log" 2>&1
for M in Off On RelevantOnly Absent; do
 for S in repeat default; do
  /tmp/late2138/target-after/debug/examples/late_probe "$D" "$M" "$S" >"$D/after-$M-$S.out" 2>"$D/after-$M-$S.err"
  [ ! -e /tmp/late2138/sink.log ]
 done
done
