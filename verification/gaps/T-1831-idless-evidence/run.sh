#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p raw
g++ -std=c++17 -Wall -Wextra -Werror client.cc -o client $(pkg-config --cflags --libs modsecurity) >raw/build.stdout 2>raw/build.stderr
for config in configs/*.conf; do
 ./client "$config" inputs.tsv >"raw/$(basename "$config").stdout" 2>"raw/$(basename "$config").stderr"
done
