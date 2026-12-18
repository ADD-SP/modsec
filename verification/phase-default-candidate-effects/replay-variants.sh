#!/bin/bash
# Run original replay first; then retain, rather than hide, adjacent residuals.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
root="$PWD/verification/phase-default-candidate-effects"
work="${1:-/tmp/T2925-replay}"
test -x "$work/native"
test -x target/debug/examples/t2925_probe
mkdir -p "$work/variants"/{inputs,results}
for f in "$root"/variants/*.conf; do
 name=$(basename "$f" .conf)
 config="$work/variants/inputs/$name.conf"
 sed "s|/tmp/T2920/audit.log|$work/variants/audit.log|g" "$f" >"$config"
 uri='/library?notice=maple&NOTICE=birch'
 [[ $name != body ]] || uri='/library?note=maple&NOTE=birch'
 "$work/native" "$config" "$uri" >"$work/variants/results/$name.native.txt"
 target/debug/examples/t2925_probe "$config" "$work/variants/results/$name.rust" "$uri" >"$work/variants/results/$name.rust.txt"
done
python "$root/normalize.py" "$work/variants/results"
python - "$work/variants/results/normalized/summary.json" <<'PY'
import json,sys
x=json.load(open(sys.argv[1]))
assert len(x)==8
assert all(v['differences']==0 for k,v in x.items() if k!='multimatch'), x
assert x['multimatch']['differences']>0, 'reassess retained residual before changing its documented status'
print('Seven ordinary variants agree; multiMatch residual preserved, NOT compatible.')
PY
