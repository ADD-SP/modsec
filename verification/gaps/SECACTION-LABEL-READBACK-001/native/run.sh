#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p raw
g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o raw-client
g++ -std=c++17 -Wall -Wextra -Werror -DLOAD_FILE client.cpp $(pkg-config --cflags --libs modsecurity) -o file-client
for conf in fixtures/*.conf; do
 name=$(basename "$conf" .conf)
 ./raw-client "$conf" transactions.tsv > "raw/$name.raw.txt" 2> "raw/$name.raw.stderr"
 ./file-client "$conf" transactions.tsv > "raw/$name.file.txt" 2> "raw/$name.file.stderr"
 if grep -q '^load_raw=-' "raw/$name.raw.txt"; then
  grep '^load_raw=-' "raw/$name.file.txt" >/dev/null
 else
  cmp "raw/$name.raw.txt" "raw/$name.file.txt"
 fi
done
