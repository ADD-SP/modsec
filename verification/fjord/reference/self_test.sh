#!/usr/bin/env bash
# Local-only author smoke checks against the unmodified installed v3.0.17 API.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --locked
cd "$root/reference"
pkg-config --atleast-version=3.0.17 modsecurity
g++ -std=c++17 -Wall -Wextra -Werror load_batch.cc -o load_batch $(pkg-config --cflags --libs modsecurity)
g++ -std=c++17 -Wall -Wextra -Werror transaction_smoke.cc -o transaction_smoke $(pkg-config --cflags --libs modsecurity)
for seed in 795318 22 987654321; do
  for mode in grammar combination; do
      "$root/target/debug/fjord-generator" --seed "$seed" --count 128 --mode "$mode" \
        | python3 check_generated.py 3>"/tmp/fjord-${mode}-${seed}-diagnostics.log" > "/tmp/fjord-${mode}-${seed}-load.tsv"
      if grep -q $'\tREJECT\t' "/tmp/fjord-${mode}-${seed}-load.tsv"; then
          echo "$mode sample rejected by v3.0.17 loader (seed $seed)" >&2
          exit 1
      fi
  done
done
# Foundation intentionally includes one invalid-phase rejection witness per
# nine-case cycle, alongside executable functional fixtures.
"$root/target/debug/fjord-generator" --seed 795318 --count 64 --mode foundation \
  | python3 check_generated.py 3>/tmp/fjord-foundation-diagnostics.log > /tmp/fjord-foundation-load.tsv
awk -F '\t' '$1 == "ACCEPT" { accepted++ } $1 == "REJECT" { rejected++ } END { exit !(accepted && rejected) }' /tmp/fjord-foundation-load.tsv
# Mutations deliberately include both valid edits and rejection cases.
"$root/target/debug/fjord-generator" --seed 795318 --count 64 --mode mutation \
  | python3 check_generated.py 3>/tmp/fjord-mutation-diagnostics.log > /tmp/fjord-mutation-load.tsv
awk -F '\t' '$1 == "ACCEPT" { accepted++ } $1 == "REJECT" { rejected++ } END { exit !(accepted && rejected) }' /tmp/fjord-mutation-load.tsv
./transaction_smoke
# Execute generated rules in one persistent reference process. Assert limited
# accepted-case outputs; these are not specific chain hit/miss assertions.
"$root/target/debug/fjord-generator" --seed 795318 --count 64 --mode foundation \
  | python3 check_generated.py 3>/tmp/fjord-foundation-tx-diagnostics.log > /tmp/fjord-foundation-tx.tsv
python3 - /tmp/fjord-foundation-tx.tsv <<'PY'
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
