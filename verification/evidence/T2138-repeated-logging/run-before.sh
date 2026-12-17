#!/bin/bash
set -eu
export TZ=UTC0 LC_ALL=C
D=/tmp/late2138/evidence
SRC=/tmp/late2138/before
[ "$(git -C "$SRC" rev-parse HEAD)" = 713dbad0855feb7da2ac977645851fe366d9b4f7 ]
g++ -std=c++17 -Wall -Wextra -Werror "$D/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/late2138/bin/native >"$D/build-native.log" 2>&1
(cd "$SRC"; CARGO_TARGET_DIR=/tmp/late2138/target cargo build --locked -p modsec --example late_probe) >"$D/build-before.log" 2>&1
for M in Off On RelevantOnly Absent; do
 rm -f /tmp/late2138/sink.log
 /tmp/late2138/bin/native "$D" "$M" >"$D/native-$M.out" 2>"$D/native-$M.err"
 if [ -e /tmp/late2138/sink.log ]; then mv /tmp/late2138/sink.log "$D/native-$M.audit"; fi
 for S in repeat default; do
  /tmp/late2138/target/debug/examples/late_probe "$D" "$M" "$S" >"$D/before-$M-$S.out" 2>"$D/before-$M-$S.err"
  [ ! -e /tmp/late2138/sink.log ]
 done
done
