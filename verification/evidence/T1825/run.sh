#!/bin/sh
# Run from the extracted evidence directory. Only local synthetic transactions.
set -eu
cd "$(dirname "$0")"
mkdir -p raw
python3 generate.py
client=$(mktemp /tmp/t1825-native-client.XXXXXX)
trap 'rm -f "$client"' EXIT HUP INT TERM
c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o "$client" >build.stdout 2>build.stderr
for config in fixtures/*.conf; do
  name=$(basename "$config" .conf)
  "$client" "$config" fixtures/cases.tsv >"raw/$name.stdout" 2>"raw/$name.stderr"
done
python3 normalize.py >normalize.stdout 2>normalize.stderr
