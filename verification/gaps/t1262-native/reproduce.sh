#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o client > build.log 2>&1
printf 'build passed\n'
for pair in 'application/json exact.json' 'application/json extra.json' 'text/plain plain.txt' 'application/x-www-form-urlencoded normal.form' 'application/x-www-form-urlencoded extra.form'; do
 set -- $pair
 ./client "$PWD/rules.conf" "$1" "$PWD/$2" > "$2.out" 2> "$2.stderr"
 printf '%s execution completed\n' "$2"
done
python3 assert_results.py
