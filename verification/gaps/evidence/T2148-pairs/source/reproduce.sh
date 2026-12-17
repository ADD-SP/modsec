#!/bin/bash
set -euo pipefail
# Provide a clean disposable checkout of the desired exact revision. No product edits.
checkout=$(cd "$1" && pwd); label=${2:-reproduced}
root=$(cd "$(dirname "$0")/.." && pwd)
expected=${3:-$(git -C "$checkout" rev-parse HEAD)}
[[ $(git -C "$checkout" rev-parse HEAD) == "$expected" ]]
[[ -z $(git -C "$checkout" status --porcelain) ]]
g++ -std=c++17 -Wall -Wextra "$root/source/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/T2148-client-native > "$root/results/native-build.log" 2>&1
python3 "$root/source/run.py" /tmp/T2148-client-native native
bash "$root/source/build-rust.sh" "$checkout" "$label"
python3 "$root/source/compare.py" "$label" > "$root/summary.json"
python3 "$root/source/validate.py" > "$root/assertion-summary.txt"

python3 "$root/source/screen.py"
