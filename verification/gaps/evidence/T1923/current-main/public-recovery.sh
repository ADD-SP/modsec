#!/usr/bin/env bash
set -eu
# Rebuild the verbatim public #923 fixture/client blocks from the checked-in transcription.
ROOT=$(cd "$(dirname "$0")" && pwd)
REPOSITORY=${REPOSITORY:-/workspace}
SHA=${SHA:-cfe96a59bcfcaf11cff1d948f6c829990440a0d1}
WORK=$(mktemp -d /tmp/t1923-public-recovery.XXXXXX)
mkdir -p "$WORK/product" "$WORK/fixture" "$WORK/results"
python3 - "$ROOT/../original-public-repro.md" "$WORK/fixture" <<'PY'
import re, sys
from pathlib import Path
doc=Path(sys.argv[1]).read_text()
out=Path(sys.argv[2])
for name in ['labels.conf','counts.conf','cases.tsv','keys.txt','native.cpp','rust.rs','compare.py']:
    match=re.search(r'#### '+re.escape(name)+r'\n\n```[^\n]*\n(.*?)\n```',doc,re.S)
    if not match: raise SystemExit(f'missing fenced public source: {name}')
    (out/name).write_text(match.group(1)+'\n')
PY
test "$(git -C "$REPOSITORY" rev-parse "$SHA^{commit}")" = "$SHA"
git -C "$REPOSITORY" archive "$SHA" | tar -x -C "$WORK/product"
mkdir -p "$WORK/product/crates/modsec/examples"
cp "$WORK/fixture/rust.rs" "$WORK/product/crates/modsec/examples/probe923.rs"
c++ -std=c++17 -Wall -Wextra "$WORK/fixture/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$WORK/native" > "$WORK/results/native-build.stdout" 2> "$WORK/results/native-build.stderr"
(cd "$WORK/product"; cargo build --locked -p modsec --example probe923 --target-dir "$WORK/target") > "$WORK/results/rust-build.stdout" 2> "$WORK/results/rust-build.stderr"
for config in labels counts; do
  "$WORK/native" "$WORK/fixture/$config.conf" "$WORK/fixture/cases.tsv" "$WORK/fixture/keys.txt" > "$WORK/results/native-$config.out" 2> "$WORK/results/native-$config.stderr"
  "$WORK/target/debug/examples/probe923" "$WORK/fixture/$config.conf" "$WORK/fixture/cases.tsv" "$WORK/fixture/keys.txt" > "$WORK/results/rust-$config.out" 2> "$WORK/results/rust-$config.stderr"
done
printf 'Rebuilt source-recovery results: %s\n' "$WORK/results"
