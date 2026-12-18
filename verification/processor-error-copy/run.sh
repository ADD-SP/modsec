#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
dir=verification/processor-error-copy
g++ -std=c++17 "$dir/native.cpp" -o /tmp/processor-copy-native $(pkg-config --cflags --libs modsecurity)
/tmp/processor-copy-native "$dir/copy.conf" "$dir" > "$dir/native.stdout" 2> "$dir/native.stderr"
cargo run --locked -p modsec --example processor_error_copy -- "$dir" > "$dir/after.stdout" 2> "$dir/after.stderr"
python3 "$dir/compare.py" --self-test
python3 "$dir/compare.py" "$dir/native.stdout" "$dir/after.stdout"
