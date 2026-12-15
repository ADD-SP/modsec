#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra client.cpp -o client $(pkg-config --cflags --libs modsecurity)
python3 generate.py
for f in *.conf; do
 case "$f" in *.streq.conf|lower_twice_control.conf) continue;; esac
 ./client "$f" Pear || test "$f" = unknown_transform.conf
done > projection.raw.txt 2> projection.stderr.txt
for f in order_upper_hex order_hex_upper phase1_lower_phase2_upper; do ./client "$f.conf" Lime; done > order.raw.txt 2> order.stderr.txt
for f in bare once twice default_only default_lower_explicit_hex default_hex_explicit_hex default_hex_reset_hex; do ./client "$f.conf" ''; done > empty.raw.txt 2> empty.stderr.txt
./client lower_twice_control.conf Pear > lower_twice.raw.txt 2> lower_twice.stderr.txt
python3 discriminate.py
for f in *.streq.conf; do ./client "$f" Pear; done > discriminate.raw.txt 2> discriminate.stderr.txt
