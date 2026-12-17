#!/bin/bash
set -euo pipefail
# Inputs: two clean disposable source checkouts of these exact commits.
before=$(cd "$1" && pwd); after=$(cd "$2" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
[[ $(git -C "$before" rev-parse HEAD) == 8add7255a0cc919a39e4868d66d2e26d39859593 ]]
[[ $(git -C "$after" rev-parse HEAD) == 06d1aa7caaf3c9e5475767a4080b77fe71f21c0f ]]
[[ -z $(git -C "$before" status --porcelain) ]]
[[ -z $(git -C "$after" status --porcelain) ]]
g++ -std=c++17 -Wall -Wextra "$root/source/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/T2148-client-native > "$root/results/native-after-build.log" 2>&1
python3 "$root/source/run.py" /tmp/T2148-client-native native
bash "$root/source/build-rust.sh" "$before" before
bash "$root/source/build-rust.sh" "$after" after
python3 "$root/source/compare.py" before after > "$root/summary.json"
python3 "$root/source/validate.py" > "$root/assertion-summary.txt"
python3 "$root/source/screen.py"
