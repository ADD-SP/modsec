#!/usr/bin/env bash
# Offline, ordinary-data public API exercise; isolate sanitizer artifacts only.
set -euo pipefail
out=${1:-/tmp/t2779-native-sanitizers}
mkdir -p "$out"
out=$(realpath "$out")
exec > >(tee "$out/run.log") 2>&1
set -x
git rev-parse HEAD
rustc -Vv
cargo -V
cc --version | head -1
pkg-config --modversion libmaxminddb
sha256sum crates/modsec/geo_abi.c crates/modsec/detector_abi.c crates/modsec/tests/fixtures/geo-city.mmdb
cat crates/modsec/vendor/libinjection/ORIGIN.md
# Explicit allowlist only: do not dump general environment.
printf 'Inherited RUSTFLAGS=%s\nInherited CFLAGS=%s\n' "${RUSTFLAGS-}" "${CFLAGS-}"
# Retain inherited Rust flags. Only this executable gains sanitizer runtime links;
# CFLAGS append instrumentation to the existing C configuration.
CARGO_TARGET_DIR="$out/target" CFLAGS="${CFLAGS-} -fsanitize=address,undefined -fno-omit-frame-pointer" \
    cargo rustc -p modsec --test request_body_contracts --locked --offline -vv -- \
    -C link-arg=-lasan -C link-arg=-lubsan > "$out/build.log" 2>&1
# Show both bridge archives really have sanitizer instrumentation.
find "$out/target/debug/build" -path '*/out/libmodsec_geo.a' -o -path '*/out/liblibinjection.a' | sort > "$out/archives.txt"
while IFS= read -r archive; do
    nm -u "$archive" > "$out/$(basename "$archive").symbols"
    grep -E '__asan_|__ubsan_' "$out/$(basename "$archive").symbols" > "$out/$(basename "$archive").sanitizer-symbols"
    cat "$out/$(basename "$archive").sanitizer-symbols"
done < "$out/archives.txt"
binary=$(find "$out/target/debug" -type f -name 'request_body_contracts-*' -executable | head -1)
test -n "$binary"
ldd "$binary"
nm -D "$binary" | grep -E '__asan_|__ubsan_' > "$out/executable-sanitizer-symbols.txt"
cat "$out/executable-sanitizer-symbols.txt"
ASAN_OPTIONS=detect_leaks=1:halt_on_error=1 UBSAN_OPTIONS=halt_on_error=1:print_stacktrace=1 \
    LD_PRELOAD="$(cc -print-file-name=libasan.so)${LD_PRELOAD:+:$LD_PRELOAD}" \
    "$binary" native_composition --nocapture --test-threads=1
