#!/usr/bin/env bash
set -eu
p=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
test "$(git -C "$p/after" rev-parse HEAD)" = ee77aeabe07b6b1c9d720db7f6c83c806e323f0f
cd "$p"
sha256sum -c physical-fixtures.sha256 > physical-check-after.txt
mkdir -p raw-after
for f in "$p"/fixtures/*.conf; do
 n=$(basename "$f" .conf)
 "$p/client-after/target/debug/t2224-pairs" "$f" "$p/inputs.tsv" > "$p/raw-after/$n.tsv" 2> "$p/raw-after/$n.stderr"
done
python3 "$p/compare.py" after > "$p/summary-after.txt"
