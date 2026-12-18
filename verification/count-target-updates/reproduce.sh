#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
r=verification/count-target-updates
out=${OUT:-/tmp/t2853-paired}; work=${WORK:-/tmp/t2853-reproduce-client}
mkdir -p "$out"
{
 git rev-parse HEAD
 rustc -Vv
 cargo -V
 pkg-config --modversion modsecurity
 pkg-config --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
 g++ --version | head -1
 for name in RUSTFLAGS CARGO_BUILD_RUSTFLAGS CARGO_HOME RUSTC_WRAPPER CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS; do printf '%s=%s\n' "$name" "${!name-}"; done
} > "$out/provenance.txt"
OUT="$out/original" WORK="$work" bash verification/appended-args-semantics/reproduce.sh
python3 "$r/generate.py" "$out/variant-inputs"
mkdir -p "$out/variants"
mapfile -t uris < "$r/variant-uris.txt"
for f in "$out"/variant-inputs/*.conf; do
 n=$(basename "$f" .conf)
 for mode in query form; do
  if [[ $mode == form ]]; then export FORM=1; else unset FORM; fi
  "$work/native" "$f" "${uris[@]}" > "$out/variants/$n.$mode.native.out" 2> "$out/variants/$n.$mode.native.err"
  "$work/target/debug/combined-probe" "$f" "${uris[@]}" > "$out/variants/$n.$mode.rust.out"
 done
done
python3 "$r/compare.py" "$out"
