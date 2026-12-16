#!/bin/bash
set -euo pipefail
ROOT=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$ROOT/raw/native" "$ROOT/raw/pre" "$ROOT/raw/post"
(cd "$ROOT" && sha256sum fixtures/* > raw/fixtures.sha256)
for file in "$ROOT"/fixtures/*.conf; do
 name=$(basename "$file" .conf)
 for mode in native pre post; do
 exe="$ROOT/native"; [ "$mode" != native ] && exe="$ROOT/target-$mode/debug/t1664-client-$mode"
 printf '%q %q %q\n' "$exe" "$file" "$ROOT/fixtures/input.txt" >> "$ROOT/raw/commands.log"
 set +e
 "$exe" "$file" "$ROOT/fixtures/input.txt" > "$ROOT/raw/$mode/$name.out" 2> "$ROOT/raw/$mode/$name.err"
 code=$?
 set -e
 echo "$name $mode $code" >> "$ROOT/raw/exit-status.txt"
 done
done
(cd "$ROOT" && sha256sum -c raw/fixtures.sha256 > raw/fixtures-unchanged.txt)
