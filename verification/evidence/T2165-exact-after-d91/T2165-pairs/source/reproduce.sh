#!/bin/bash
set -euo pipefail
# Execute only in disposable local source checkouts; never modifies source.
# Usage: bash source/reproduce.sh /path/to/clean-checkout label exact-sha
root=$(cd "$(dirname "$0")/.." && pwd)
g++ -std=c++17 -Wall -Wextra "$root/source/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/T2165-native > "$root/results/native-build.log" 2>&1
python3 "$root/source/run.py" /tmp/T2165-native native
bash "$root/source/build-rust.sh" "$1" "$2" "$3"
python3 "$root/source/compare.py" "$2" > "$root/results/comparison.txt"
