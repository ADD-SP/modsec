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
        | python3 check_generated.py > "/tmp/fjord-${mode}-${seed}-load.tsv"
      if grep -q '^REJECT' "/tmp/fjord-${mode}-${seed}-load.tsv"; then
          echo "$mode sample rejected by v3.0.17 loader (seed $seed)" >&2
          exit 1
      fi
  done
done
# Foundation intentionally includes one invalid-phase rejection witness per
# nine-case cycle, alongside executable functional fixtures.
"$root/target/debug/fjord-generator" --seed 795318 --count 64 --mode foundation \
  | python3 check_generated.py > /tmp/fjord-foundation-load.tsv
grep -q '^ACCEPT' /tmp/fjord-foundation-load.tsv
grep -q '^REJECT' /tmp/fjord-foundation-load.tsv
# Mutations deliberately include both valid edits and rejection cases.
"$root/target/debug/fjord-generator" --seed 795318 --count 64 --mode mutation \
  | python3 check_generated.py > /tmp/fjord-mutation-load.tsv
grep -q '^ACCEPT' /tmp/fjord-mutation-load.tsv
grep -q '^REJECT' /tmp/fjord-mutation-load.tsv
./transaction_smoke
# Execute generated rules in one persistent reference process. Assert an
# observed positive and a negative chain witness (IDs are engine log output).
"$root/target/debug/fjord-generator" --seed 795318 --count 64 --mode foundation \
  | python3 check_generated.py > /tmp/fjord-foundation-tx.tsv
grep -q $'\t[0-9][0-9]*,\?[0-9]*\t' /tmp/fjord-foundation-tx.tsv
grep -q $'\t403$' /tmp/fjord-foundation-tx.tsv
grep -q $'\t\t0$' /tmp/fjord-foundation-tx.tsv
