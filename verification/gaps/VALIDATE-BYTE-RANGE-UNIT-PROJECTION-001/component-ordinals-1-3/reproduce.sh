#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../../.."
evidence=verification/gaps/VALIDATE-BYTE-RANGE-UNIT-PROJECTION-001/component-ordinals-1-3
pkg-config --modversion modsecurity yajl
c++ -std=c++17 "$evidence/native_component.cc" -I/opt/modsecurity-3.0.17 \
  $(pkg-config --cflags --libs modsecurity yajl) -Wl,-rpath,/usr/local/lib \
  -o /tmp/t2535-native-component
/tmp/t2535-native-component "$evidence/originals.json"
cargo test -p modsec --lib ordinary_unit_range_components --locked -- --nocapture
