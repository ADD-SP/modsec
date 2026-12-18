#!/usr/bin/env bash
# Offline only. Existing runners preserve all originals, held rows and faults.
set -euo pipefail
out=$(realpath -m "${1:?usage: reproduce_reconciliation.sh OUTPUT_DIRECTORY}")
mkdir -p "$out"
export CARGO_NET_OFFLINE=true
bash verification/unit-replay/reproduce_operators.sh "$out/operators"
bash verification/unit-replay/reproduce_transformations.sh "$out/transformations"
python3 -m unittest discover -s verification/unit-inventory -p test_reconcile.py -v
python3 verification/unit-inventory/reconcile.py --operators "$out/operators" \
  --transformations "$out/transformations" --output "$out/accounting"
