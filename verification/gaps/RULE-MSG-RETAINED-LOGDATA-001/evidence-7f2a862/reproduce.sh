#!/bin/bash
set -euo pipefail
# Extract evidence to /tmp/t1645-measure. REPO must contain the recorded Git objects.
root=/tmp/t1645-measure
repo=${REPO:-/workspace}
cd "$root"
for side in before after; do
 test ! -e "$root/$side" || { echo "Use a clean scratch environment: $root/$side exists" >&2; exit 1; }
 test ! -e "/tmp/t1645-target-$side" || { echo "Fresh target required" >&2; exit 1; }
 mkdir "$side"
done
git -C "$repo" archive b77a77e84b5f3adcb8bb92b04588c004d7c7e82e | tar -x -C before
git -C "$repo" archive 8369e7f3bb70c281f19bee266106cec985d7f045 | tar -x -C after
for side in before after; do
 mkdir -p "$side/crates/modsec/examples"
 cp client.rs "$side/crates/modsec/examples/t1645_measure.rs"
done
bash build.sh > build-status.log 2>&1
# Require all three builds to succeed independently.
test "$(grep -c 'build_exit=0' build-status.log)" = 3
python3 run.py
python3 normalize.py > checked.txt
