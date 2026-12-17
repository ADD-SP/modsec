#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$root"
out=${1:-/tmp/header-capture-replay}
mkdir -p "$out"
c++ -std=c++17 -Wall -Wextra -Werror verification/header-capture-replay/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --locked --example header_garden
for conf in "$root"/verification/header-capture-replay/*.conf; do
    name=$(basename "$conf" .conf)
    "$out/native" "$conf" verification/header-capture-replay/inputs.tsv > "$out/$name.native"
    GARDEN_CONFIG="$conf" GARDEN_INPUT="$root/verification/header-capture-replay/inputs.tsv" cargo run -p modsec --locked --example header_garden > "$out/$name.rust"
    cmp "$out/$name.native" "$out/$name.rust"
done
