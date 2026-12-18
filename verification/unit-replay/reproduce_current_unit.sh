#!/usr/bin/env bash
# Cumulative ordinary local public API observations; excluded rows never dispatch.
set -euo pipefail
out="$(realpath -m "${1:?usage: reproduce_current_unit.sh OUTPUT_DIRECTORY}")"
mkdir -p "$out"
exec > >(tee "$out/commands.log") 2>&1
set -x
export CARGO_NET_OFFLINE=true
git rev-parse HEAD
rustc --version
cargo --version
python3 --version
g++ --version
pkg-config --modversion modsecurity libpcre2-8
python3 - <<'PY'
import hashlib, json, os, pathlib, tarfile
allow = ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTUP_TOOLCHAIN', 'CARGO_BUILD_TARGET', 'LANG', 'LC_ALL')
print(json.dumps({k: os.environ[k] for k in allow if k in os.environ}))
archive = pathlib.Path('/opt/modsecurity-v3.0.17.tar.gz')
assert hashlib.sha256(archive.read_bytes()).hexdigest() == 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50'
count = 0
with tarfile.open(archive) as tar:
    for member in tar.getmembers():
        parts = pathlib.PurePosixPath(member.name).parts[1:]
        if member.isfile() and parts and parts[0] in ('src', 'test', 'headers'):
            local = pathlib.Path('/opt/modsecurity-3.0.17').joinpath(*parts)
            assert local.read_bytes() == tar.extractfile(member).read(), str(local)
            count += 1
print('pristine archive files compared:', count)
PY
sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3 Cargo.lock \
  verification/unit-replay/{current_unit.py,paired_operators.py,paired_operators_native.cpp,transformation_execution.py} \
  verification/unit-inventory/{sources.json,cases.jsonl,reference_runner.cpp}
cargo build --locked -p modsec-unit-replay
cargo test --locked -p modsec-unit-replay
cargo clippy --locked -p modsec-unit-replay --all-targets -- -D warnings
cargo +nightly fmt --all -- --check
g++ -std=c++17 -Wall -Wextra -Werror -Wno-unused-parameter \
  -isystem /opt/modsecurity-3.0.17 -isystem /opt/modsecurity-3.0.17/test/common -isystem /usr/local/include \
  verification/unit-replay/paired_operators_native.cpp /opt/modsecurity-3.0.17/test/common/custom_debug_log.cc \
  -L/usr/local/lib -lmodsecurity -Wl,-rpath,/usr/local/lib -o "$out/native-operators"
python3 - <<'PY'
import sys
sys.path.insert(0, 'verification/unit-inventory')
import run_reference
run_reference.build_runner()
PY
cp /tmp/modsec-reference-runner "$out/native-transforms"
cat > "$out/version.cpp" <<'CPP'
#include <modsecurity/modsecurity.h>
#include <iostream>
int main() { modsecurity::ModSecurity engine; std::cout << engine.whoAmI() << '\n'; }
CPP
g++ "$out/version.cpp" -lmodsecurity -o "$out/version"
"$out/version"
ldd "$out/native-operators"
sha256sum target/debug/modsec-unit-replay "$out/native-operators" "$out/native-transforms"
TRANSFORM_RUST="$PWD/target/debug/modsec-unit-replay" TRANSFORM_NATIVE="$out/native-transforms" \
UNIT_RUST="$PWD/target/debug/modsec-unit-replay" UNIT_NATIVE="$out/native-operators" \
  python3 -m unittest discover -s verification/unit-replay -p 'test_*.py' -v
python3 -m unittest discover -s verification/unit-inventory -p test_paired_report.py -v
python3 verification/unit-replay/current_unit.py --output "$out/replay" \
  --rust target/debug/modsec-unit-replay --native-operators "$out/native-operators" --native-transforms "$out/native-transforms"
