#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
: "${OPAL_CANDIDATE:?set OPAL_CANDIDATE to separately built candidate adapter}"
: "${OPAL_REFERENCE:?set OPAL_REFERENCE to official reference adapter}"
cargo run --quiet --bin opal-diff -- "$OPAL_CANDIDATE" "$OPAL_REFERENCE" < evidence/schema-smoke.jsonl |
  python3 -c 'import json,sys; r=json.load(sys.stdin); assert r["status"] == "equal", r; assert r["actual_normalized"] == r["reference_normalized"]; assert r["reference_raw"]["version"] == "ModSecurity v3.0.17 (Linux)"; tx=r["actual_normalized"]["transactions"]; assert len(tx)==2 and all(len(t["probes"])==6 for t in tx), r; assert r["input"]["transactions"][0]["request_headers"] == [["X-Dup","first"],["X-Dup","second"]]; assert r["input"]["transactions"][0]["request_body"] == [[65,0],[255,66]]; print("adapter schema smoke equal: two transactions, six phase probes, ordered duplicate headers and byte chunks")'
