#!/usr/bin/env bash
set -eu
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"
D=verification/gaps/DEFAULT-CROSS-PHASE-FALLBACK-001
cargo test -p modsec --test default_transform_phase_selection --locked
g++ -std=c++17 -Wall -Wextra "$D/native.cpp" $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/default-cross-native
/tmp/default-cross-native "$PWD/$D/rules.conf" "$PWD/$D/input.txt"
