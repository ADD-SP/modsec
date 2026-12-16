#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p raw
python3 generate.py
client=$(mktemp /tmp/fruit-default-client.XXXXXX)
trap 'rm -f "$client"' EXIT
g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o "$client"
for spec in 'lower_hex lower hex' 'hex_lower hex lower' 'hex_hex hex hex' 'trim_hex trim hex' 'hex_trim hex trim' 'lower_reset_hex lower reset_hex'; do
  read -r name first second <<< "$spec"
  cat "fixtures/${name}_unit1.conf" "fixtures/${name}_unit2.conf" | cmp - "fixtures/combined_${name}.conf"
  for origin in shared path; do
    "$client" "$origin" hit fixtures/engine.conf fixtures/before.conf "fixtures/$first.conf" fixtures/between.conf "fixtures/$second.conf" fixtures/after.conf > "raw/${name}_${origin}_many.txt"
    "$client" "$origin" hit "fixtures/${name}_unit1.conf" "fixtures/${name}_unit2.conf" > "raw/${name}_${origin}_two.txt"
    "$client" "$origin" hit "fixtures/combined_${name}.conf" > "raw/${name}_${origin}_combined.txt"
  done
done
for single in none lower hex trim; do
  files=(fixtures/engine.conf fixtures/before.conf)
  if [[ "$single" != none ]]; then files+=("fixtures/$single.conf"); fi
  files+=(fixtures/between.conf fixtures/after.conf)
  "$client" shared hit "${files[@]}" > "raw/single_${single}.txt"
done
"$client" shared hit fixtures/engine.conf fixtures/before.conf fixtures/lower.conf fixtures/between.conf fixtures/invalid.conf fixtures/after.conf > raw/invalid.txt
"$client" shared hit fixtures/lower_hex_unit1.conf fixtures/lower_hex_unit2.conf fixtures/rule_hex.conf > raw/rule_hex.txt
"$client" shared miss fixtures/lower_hex_unit1.conf fixtures/lower_hex_unit2.conf > raw/all_miss.txt
python3 assert_results.py
