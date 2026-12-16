#!/bin/sh
set -eu
evidence=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo=$(CDPATH= cd -- "$evidence/../../.." && pwd)
cd "$repo"
RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1567_probe
probe="$repo/target/debug/examples/t1567_probe"
for side in request response; do
    for transform in none lowercase; do
        case_name="$side-$transform"
        "$probe" "$evidence/$case_name.conf" "$evidence/fixtures.tsv" "$side" \
            > "$evidence/post-rust-$case_name.raw" \
            2> "$evidence/post-rust-$case_name.stderr"
    done
done
for case_name in response lower request request-lower; do
    config="$evidence/original-$case_name.conf"
    "$probe" "$config" "$evidence/original-cases.tsv" original \
        > "$evidence/post-rust-original-$case_name.raw" \
        2> "$evidence/post-rust-original-$case_name.stderr"
done
"$probe" "$evidence/original-minimal-response.conf" \
    "$evidence/original-minimal.tsv" original \
    > "$evidence/post-rust-original-minimal.raw" \
    2> "$evidence/post-rust-original-minimal.stderr"
