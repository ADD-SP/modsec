#!/usr/bin/env bash
# Local-only author smoke checks against the unmodified installed v3.0.17 API.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --locked
cd "$root/reference"
tmpdir="$(mktemp -d "${TMPDIR:-/tmp}/fjord-self-test.XXXXXX")"
echo "Fjord self-test evidence: $tmpdir"
cp check_generated.py "$tmpdir/check_generated.py"
pkg-config --atleast-version=3.0.17 modsecurity
g++ -std=c++17 -Wall -Wextra -Werror load_batch.cc -o "$tmpdir/load_batch" $(pkg-config --cflags --libs modsecurity)
g++ -std=c++17 -Wall -Wextra -Werror transaction_smoke.cc -o "$tmpdir/transaction_smoke" $(pkg-config --cflags --libs modsecurity)
for seed in 795318 22 987654321; do
  for mode in grammar combination; do
      "$root/target/debug/fjord-generator" --seed "$seed" --count 128 --mode "$mode" > "$tmpdir/${mode}-${seed}.jsonl"
      python3 "$tmpdir/check_generated.py" "$tmpdir/${mode}-${seed}-diagnostics.log" < "$tmpdir/${mode}-${seed}.jsonl" > "$tmpdir/${mode}-${seed}-load.tsv"
      test -f "$tmpdir/${mode}-${seed}-diagnostics.log"
      if grep -q '^REJECT\s' "$tmpdir/${mode}-${seed}-load.tsv"; then
          echo "$mode sample rejected by v3.0.17 loader (seed $seed)" >&2
          exit 1
      fi
  done
done
# Foundation intentionally includes one invalid-phase rejection witness per
# nine-case cycle, alongside executable functional fixtures.
"$root/target/debug/fjord-generator" --seed 795318 --count 64 --mode foundation \
  > "$tmpdir/foundation.jsonl"
python3 "$tmpdir/check_generated.py" "$tmpdir/foundation-diagnostics.log" < "$tmpdir/foundation.jsonl" > "$tmpdir/foundation-load.tsv"
test -f "$tmpdir/foundation-diagnostics.log"
awk -F '\t' '$1 == "ACCEPT" { accepted++ } $1 == "REJECT" { rejected++ } END { exit !(accepted && rejected) }' "$tmpdir/foundation-load.tsv"
# Mutations deliberately include both valid edits and rejection cases.
"$root/target/debug/fjord-generator" --seed 795318 --count 64 --mode mutation \
  > "$tmpdir/mutation.jsonl"
python3 "$tmpdir/check_generated.py" "$tmpdir/mutation-diagnostics.log" < "$tmpdir/mutation.jsonl" > "$tmpdir/mutation-load.tsv"
test -f "$tmpdir/mutation-diagnostics.log"
awk -F '\t' '$1 == "ACCEPT" { accepted++ } $1 == "REJECT" { rejected++ } END { exit !(accepted && rejected) }' "$tmpdir/mutation-load.tsv"
"$tmpdir/transaction_smoke" 2>"$tmpdir/transaction-smoke.stderr.log"
# Portable profile: emitted 64-bit REQUEST_URI/operator pairs must load and
# produce both actual matches and non-matches over several independent seeds.
for seed in 11 42 987654321; do
  "$root/target/debug/fjord-generator" --seed "$seed" --count 96 --mode combination --profile portable > "$tmpdir/portable-$seed.jsonl"
  python3 "$tmpdir/check_generated.py" "$tmpdir/portable-$seed-diagnostics.log" < "$tmpdir/portable-$seed.jsonl" > "$tmpdir/portable-$seed-load.tsv"
  test -f "$tmpdir/portable-$seed-diagnostics.log"
  if grep -q '^REJECT\s' "$tmpdir/portable-$seed-load.tsv"; then
    echo "portable sample rejected by v3.0.17 loader (seed $seed)" >&2
    exit 1
  fi
done
# Assert public-v3.0.17 execution effects for each emitted portable fixture:
# the paired URI hits or misses, observed through the logged marker rule ID.
"$root/target/debug/fjord-generator" --seed 42 --count 96 --mode combination --profile portable > "$tmpdir/portable-effects.jsonl"
python3 "$tmpdir/check_generated.py" "$tmpdir/portable-effects-diagnostics.log" < "$tmpdir/portable-effects.jsonl" > "$tmpdir/portable-effects.tsv"
python3 - "$tmpdir/portable-effects.jsonl" "$tmpdir/portable-effects.tsv" <<'PY'
import json, sys
cases = [json.loads(line) for line in open(sys.argv[1])]
results = [line.rstrip("\n").split("\t") for line in open(sys.argv[2])]
assert len(cases) == len(results) == 96
hits = misses = 0
for case, row in zip(cases, results):
    assert row[0] == "ACCEPT", (case["id"], row)
    uri = case["transactions"][0]["uri"]
    match = "/fjord-token-" in uri
    hits += int(match)
    misses += int(not match)
    observed = set(filter(None, row[2].split(",")))
    assert ("900000" in observed) == match, (case["id"], uri, observed, match)
assert hits and misses, (hits, misses)
PY
# Execute generated rules in one persistent reference process. Assert limited
# accepted-case outputs; these are not specific chain hit/miss assertions.
"$root/target/debug/fjord-generator" --seed 795318 --count 64 --mode foundation \
  > "$tmpdir/foundation-tx.jsonl"
python3 "$tmpdir/check_generated.py" "$tmpdir/foundation-tx-diagnostics.log" < "$tmpdir/foundation-tx.jsonl" > "$tmpdir/foundation-tx.tsv"
test -f "$tmpdir/foundation-tx-diagnostics.log"
python3 - "$tmpdir/foundation-tx.tsv" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1]), delimiter="\t"))
assert rows and all(len(row) == 4 for row in rows)
statuses = [row[0] for row in rows]
assert all(status in {"ACCEPT", "REJECT"} for status in statuses), "unknown loader status"
assert "ACCEPT" in statuses, "no foundation rule loaded"
assert all(row[1] for row in rows), "missing generated case IDs"
accepted = [row for row in rows if row[0] == "ACCEPT"]
assert any(row[2] for row in accepted), "no accepted rules actually matched"
assert any(row[3] == "403" for row in accepted), "no accepted case caused 403"
assert any(row[2] and row[3] == "0" for row in accepted), "no accepted matched non-blocking case"
PY
