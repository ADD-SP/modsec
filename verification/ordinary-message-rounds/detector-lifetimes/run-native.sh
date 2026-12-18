#!/usr/bin/env bash
# Bounded public legal-call diagnostics, not an oracle or a safety proof.
set -euo pipefail
root=${1:?checkout required}
expected=${2:?exact expected SHA required}
out=${3:?absolute output directory required}
cd "$root"
[[ $(git rev-parse HEAD) == "$expected" ]]
git diff --exit-code
mkdir -p "$out"
{
 git rev-parse HEAD
 rustc -Vv
 cargo -V
 cc --version | head -1
 for key in RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_TARGET_DIR; do printf '%s=%s\n' "$key" "${!key-}"; done
 sha256sum crates/modsec/detector_abi.c crates/modsec/src/detector.rs crates/modsec/vendor/libinjection/src/*.c
} > "$out/environment.txt"
# Preserve inherited Rust flags. Native diagnostic flags trigger cc recompilation.
export CFLAGS="${CFLAGS-} -fsanitize=address,undefined -fno-omit-frame-pointer -g"
printf 'CFLAGS=%s\n' "$CFLAGS" >> "$out/environment.txt"
cargo rustc -p modsec --locked --test message_logging --message-format=json-render-diagnostics -vv -- -l asan -l ubsan > "$out/build.jsonl" 2> "$out/build.stderr"
python3 - "$out/build.jsonl" > "$out/executable.txt" <<'PY'
import json, sys
executables = []
for line in open(sys.argv[1]):
    # Cargo -vv interleaves this crate's build-script transcript with JSON.
    # Keep it in the raw log; reject all other non-JSON records.
    if line.startswith('[modsec 0.1.0] '):
        continue
    event = json.loads(line)
    if event.get('reason') == 'compiler-artifact' and event.get('target', {}).get('name') == 'message_logging' and event.get('executable'):
        executables.append(event['executable'])
assert len(executables) == 1, executables
print(executables[0])
PY
executable=$(cat "$out/executable.txt")
target=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
find "$target/debug/build" -name liblibinjection.a -print -exec nm -u '{}' \; > "$out/native-symbols.txt"
grep '__asan_' "$out/native-symbols.txt" > "$out/asan-symbols.txt"
grep '__ubsan_' "$out/native-symbols.txt" > "$out/ubsan-symbols.txt"
ASAN_OPTIONS=detect_leaks=1:halt_on_error=1 UBSAN_OPTIONS=halt_on_error=1:print_stacktrace=1 LD_PRELOAD="$(cc -print-file-name=libasan.so)" "$executable" detector_round_lifetimes --nocapture > "$out/run.stdout" 2> "$out/run.stderr"
git diff --exit-code
printf 'PASS: native ASan+UBSan detector round/lifetime diagnostics\n'
