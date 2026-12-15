#!/bin/bash
set -eu
cd /tmp/resource-measure
g++ -std=c++17 -Wall -Wextra client.cc -o client $(pkg-config --cflags --libs modsecurity)
./client main.conf /read /write /read /pear /overwrite /read /unset /read /write > main.out 2>&1
./client unbound.conf /read /write /read /overwrite /read /unset /read > unbound.out 2>&1
./client rebind.conf /switch /read /pear > rebind.out 2>&1
for f in uppercase missing_equals empty_key unknown colon_write; do ./client "$f.conf" /write /read > "$f.out" 2>&1; done
python3 assertions.py
