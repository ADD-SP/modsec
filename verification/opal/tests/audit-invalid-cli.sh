#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
: "${OPAL_CANDIDATE:?set OPAL_CANDIDATE to the source-built candidate adapter}"
: "${OPAL_REFERENCE:?set OPAL_REFERENCE to the local reference adapter}"
cargo build --release --locked --manifest-path "$here/opal/Cargo.toml"
cli="$here/target/release/opal-diff"
out=$("$cli" "$OPAL_CANDIDATE" "$OPAL_REFERENCE" < "$here/evidence/audit-on-tx0-variant.input.jsonl")
python3 -c 'import json,sys; x=json.loads(sys.stdin.read()); assert x["status"] == "inconclusive", x["status"]; assert "transaction indexes [0]" in x["note"], x["note"]; assert x["actual_raw"]["transactions"][0]["audit_raw"]; assert x["reference_raw"]["transactions"][0]["audit_raw"]; assert x["actual_normalized"]["transactions"][0]["audit_observation"]["raw"]; assert x["reference_normalized"]["transactions"][0]["audit_observation"]["raw"]' <<< "$out"
printf '%s\n' 'audit invalid CLI regression passed'
