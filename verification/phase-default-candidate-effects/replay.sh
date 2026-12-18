#!/bin/bash
# Local public API replay; no network requests or redirect following.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
source_root="$PWD/verification/phase-default-candidate-effects"
work="${1:-/tmp/T2925-replay}"
mkdir -p "$work"/{inputs,results}
for f in "$source_root"/inputs/*.conf; do
  sed "s|/tmp/T2920/audit.log|$work/audit.log|g" "$f" >"$work/inputs/$(basename "$f")"
done
example=crates/modsec/examples/t2925_probe.rs
test ! -e "$example"
trap 'rm -f "$example"' EXIT
cp "$source_root/probe.rs" "$example"
CARGO_NET_OFFLINE=true cargo build -p modsec --example t2925_probe --locked
c++ -std=c++17 "$source_root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$work/native"
for f in "$work"/inputs/*.conf; do
  name=$(basename "$f" .conf)
  uri='/library?notice=maple&NOTICE=birch'
  if [[ $name == *single-query* ]]; then uri='/library?notice=maple'; fi
  rm -f "$work/audit.log"
  "$work/native" "$f" "$uri" >"$work/results/$name.native.txt" 2>"$work/results/$name.native.stderr"
  test ! -f "$work/audit.log" || cp "$work/audit.log" "$work/results/$name.native.audit"
  target/debug/examples/t2925_probe "$f" "$work/results/$name.rust" "$uri" >"$work/results/$name.rust.txt" 2>"$work/results/$name.rust.stderr"
done
python "$source_root/normalize.py" "$work/results"
python - "$work/results/normalized/summary.json" <<'PY'
import json,sys
x=json.load(open(sys.argv[1]))
assert len(x)==10 and all(v['differences']==0 for v in x.values()), x
PY
