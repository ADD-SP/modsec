#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$root"
out=${1:-/tmp/header-name-final}
mkdir -p "$out"
c++ -std=c++17 -Wall -Wextra -Werror verification/header-name-final/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --locked --example header_name_final
for kind in final replay; do
    "$out/native" "verification/header-name-final/$kind.conf" verification/header-name-final/inputs.tsv > "$out/$kind.native"
    GARDEN_CONFIG="$root/verification/header-name-final/$kind.conf" GARDEN_INPUT="$root/verification/header-name-final/inputs.tsv" cargo run -q -p modsec --locked --example header_name_final > "$out/$kind.rust"
    cmp "$out/$kind.native" "$out/$kind.rust"
    cmp "verification/header-name-final/$kind.native" "$out/$kind.native"
done
