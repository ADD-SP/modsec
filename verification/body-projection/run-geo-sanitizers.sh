#!/usr/bin/env bash
# Evidence fixture, run from repository root. No Rust flags are replaced.
# Usage: bash verification/body-projection/run-geo-sanitizers.sh ARCHIVE OUTPUT_DIR
set -euo pipefail
archive=$(realpath "$1")
out=$2
mkdir -p "$out"
out=$(realpath "$out")
expected=1bfbf8efba3ed6462e04e225906ad5ce5fe958aa3d626a1235b2a2253d600743
printf '%s  %s\n' "$expected" "$archive" | sha256sum -c -
# Original release: https://github.com/maxmind/libmaxminddb/releases/download/1.12.2/libmaxminddb-1.12.2.tar.gz
# Build in a new directory; do not clean or redirect the shared Cargo target.
mkdir "$out/source" "$out/install"
tar -xzf "$archive" -C "$out/source" --strip-components=1
flags='-fsanitize=address,undefined -fno-omit-frame-pointer -g'
{
    git rev-parse HEAD
    rustc -Vv
    cargo -V
    cc --version
    ld --version | head -1
    printf 'native instrumentation: %s\n' "$flags"
    sha256sum "$archive"
} > "$out/versions.txt"
(
    cd "$out/source"
    CFLAGS="${CFLAGS:-} $flags" LDFLAGS="${LDFLAGS:-} $flags" \
        ./configure --prefix="$out/install" --disable-binaries --disable-tests
    make -j2
    make install
) > "$out/native-build.log" 2>&1
lib="$out/install/lib"
nm -D "$lib/libmaxminddb.so" > "$out/dependency-symbols.txt"
grep -q __asan_ "$out/dependency-symbols.txt"
grep -q __ubsan_ "$out/dependency-symbols.txt"
CFLAGS="${CFLAGS:-} $flags" \
    cargo rustc --locked -p modsec --test label_semantics --message-format=json \
    -- -L "native=$lib" -C link-arg=-lasan -C link-arg=-lubsan \
    > "$out/rust-build.jsonl" 2> "$out/rust-build.stderr"
exe=$(python3 - "$out/rust-build.jsonl" <<'PY'
import json, sys
paths = [d['executable'] for line in open(sys.argv[1])
         if (d := json.loads(line)).get('target', {}).get('name') == 'label_semantics'
         and d.get('executable')]
assert len(paths) == 1, paths
print(paths[0])
PY
)
printf '%s\n' "$exe" > "$out/executable.txt"
nm "$exe" > "$out/executable-symbols.txt"
for symbol in modsec_geo_open modsec_geo_lookup modsec_geo_close __asan_ __ubsan_; do
    grep -q "$symbol" "$out/executable-symbols.txt"
done
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
ldd "$exe" > "$out/linked-libraries.txt"
grep -F "$lib/libmaxminddb.so" "$out/linked-libraries.txt"
LD_PRELOAD="$(cc -print-file-name=libasan.so)${LD_PRELOAD:+:$LD_PRELOAD}" \
    ASAN_OPTIONS=detect_leaks=1:halt_on_error=1 \
    UBSAN_OPTIONS=halt_on_error=1:print_stacktrace=1 \
    "$exe" body_geo_safety --nocapture > "$out/run.log" 2>&1
cat "$out/run.log"
grep -q '1 passed; 0 failed' "$out/run.log"
