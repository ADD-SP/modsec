#!/bin/sh
# Run from repository root; only these fresh local synthetic text bodies are read.
set -eu
evidence=verification/gaps/NAME-ALL-MATCH-PROJECTION-001
example=crates/modsec/examples/t2565_projection.rs
test ! -e "$example"
trap 'python3 -c "from pathlib import Path; Path(\"$example\").unlink(missing_ok=True)"' EXIT
cp "$evidence/rust.rs" "$example"
c++ -std=c++17 "$evidence/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2565-native
for case in full reduced duplicate single; do
    if [ "$case" = full ]; then body="$evidence/body.txt"; else body="$evidence/$case.body.txt"; fi
    /tmp/t2565-native "$body" > "/tmp/t2565-$case.native.stdout"
    cargo run -p modsec --example t2565_projection --locked --offline -- "$body" > "/tmp/t2565-$case.rust.stdout"
    cmp "/tmp/t2565-$case.native.stdout" "/tmp/t2565-$case.rust.stdout"
    if [ "$case" = full ]; then expected="$evidence/native.stdout"; else expected="$evidence/$case.native.stdout"; fi
    cmp "$expected" "/tmp/t2565-$case.native.stdout"
done
