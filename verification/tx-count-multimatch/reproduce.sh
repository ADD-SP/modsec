#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
r=verification/tx-count-multimatch
w=${WORK:-/tmp/t2865-probe}; out=${OUT:-/tmp/t2865-rounds}
WORK="$w" OUT="$out/original" bash verification/tx-count-capture/reproduce.sh
python3 verification/tx-count-capture/compare.py "$out/original" --include-outstanding
mkdir -p "$out/additional"
for f in "$r"/inputs/*.conf; do
 n=$(basename "$f" .conf)
 "$w/native" "$f" / /garden?petal=Rose / > "$out/additional/$n.native.out" 2> "$out/additional/$n.native.err"
 "$w/target/debug/combined-probe" "$f" / /garden?petal=Rose / > "$out/additional/$n.rust.out"
done
python3 - "$out/additional" <<'PY'
import sys
from pathlib import Path
sys.path.insert(0, 'verification/tx-count-capture')
from compare import compare
root = Path(sys.argv[1])
for name in ['optional-rounds', 'unchanged-rounds', 'distinct-rounds']:
    assert compare((root / f'{name}.native.out').read_text(),
                   (root / f'{name}.rust.out').read_text(), 3, False), name
print('3 additional file pairs / 9 transactions: equal')
PY
