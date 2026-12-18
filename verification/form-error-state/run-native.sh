#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
out=${1:?output directory required}
mkdir -p "$out"
c++ -std=c++17 -Wall -Wextra -Werror verification/form-error-state/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
for name in form-ordinary form-exact form-overflow form-empty form-size-exact form-size-overflow json-exact json-overflow plain; do
    type=application/x-www-form-urlencoded
    rules=verification/form-error-state/rules.conf
    case "$name" in json-*) type=application/json;; plain) type=text/plain;; form-size-*) rules=verification/form-error-state/size.rules.conf;; esac
    "$out/native" "$rules" "$type" "verification/form-error-state/$name.body" "$name" > "$out/$name.raw" 2> "$out/$name.stderr"
done
