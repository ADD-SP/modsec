#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
repo=$(git -C "$root" rev-parse --show-toplevel)
cd "$repo"
c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/T-1763/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/T-1763-native-authored
for config in verification/gaps/T-1763/fixtures/*-colon.conf; do
 name=$(basename "$config" .conf)
 /tmp/T-1763-native-authored "$PWD/$config" "$PWD/verification/gaps/T-1763/inputs.tsv" >"verification/gaps/T-1763/author-pair/native-$name.stdout" 2>"verification/gaps/T-1763/author-pair/native-$name.stderr"
 echo 0 >"verification/gaps/T-1763/author-pair/native-$name.status"
done
