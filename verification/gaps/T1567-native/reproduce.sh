#!/bin/sh
set -eu
# Inspect source first. Run inside extracted text-only bundle.
cd "$(dirname "$0")"
ulimit -c 0
python3 generate.py
g++ -std=c++17 -Wall -Wextra -Werror client.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t1567-native-client
g++ -std=c++17 -Wall -Wextra -Werror original-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1567-original-client
for side in request response; do
 for t in none lowercase; do
  c=$side-$t
  /tmp/t1567-native-client "$PWD/$c.conf" "$PWD/fixtures.tsv" "$side" > "$c.raw" 2> "$c.stderr"
 done
done
for c in original-response.conf original-lower.conf original-request.conf original-request-lower.conf; do
 /tmp/t1567-original-client "$PWD/$c" "$PWD/original-cases.tsv" > "$c.raw" 2> "$c.stderr"
done
/tmp/t1567-original-client "$PWD/original-minimal-response.conf" "$PWD/original-minimal.tsv" > original-minimal.raw 2> original-minimal.stderr
python3 summarize.py
