#!/bin/sh
set -eu
cd "$(dirname "$0")"
python3 make_fixtures.py
python3 check_reference.py > reference-provenance.reproduced.txt
g++ -std=c++17 -O2 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o client
# The exact original input path was /tmp/t1185-native/<kind>-<mode>.
# After extraction elsewhere this script intentionally uses its current absolute path.
for stem in xml-On xml-OnlyArgs form-On form-OnlyArgs json-On json-OnlyArgs; do
 ./client "$(pwd)/$stem" > "$stem.reproduced.txt" 2> "$stem.reproduced.stderr.txt"
done
