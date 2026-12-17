#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$root"
out=${1:-/tmp/header-garden}
mkdir -p "$out"
c++ -std=c++17 -Wall -Wextra -Werror verification/header-garden/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --locked --example header_garden
for conf in "$root"/verification/header-garden/*.conf; do
    name=$(basename "$conf" .conf)
    "$out/native" "$conf" verification/header-garden/inputs.tsv > "$out/$name.native"
    GARDEN_CONFIG="$conf" GARDEN_INPUT="$root/verification/header-garden/inputs.tsv" cargo run -p modsec --locked --example header_garden > "$out/$name.rust"
done
"$out/native" verification/header-garden/minimized/capture.conf verification/header-garden/minimized/inputs.tsv > "$out/minimized.native"
GARDEN_CONFIG="$root/verification/header-garden/minimized/capture.conf" GARDEN_INPUT="$root/verification/header-garden/minimized/inputs.tsv" cargo run -p modsec --locked --example header_garden > "$out/minimized.rust"
for native in "$out"/*.native; do
    cmp "$native" "${native%.native}.rust"
done
