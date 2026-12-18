#!/usr/bin/env bash
# Offline, pristine original runner: only the screened ordinary phpArgsNames file.
set -euo pipefail
out=$(realpath -m "${1:?usage: reproduce_selection.sh OUTPUT_DIRECTORY}")
mkdir -p "$out"
exec > >(tee "$out/commands.log") 2>&1
set -x
git rev-parse HEAD
python3 --version
g++ --version
rustc --version
cargo --version
pkg-config --modversion modsecurity
python3 - <<'PYENV'
import json, os
allow = ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTUP_TOOLCHAIN', 'CARGO_BUILD_TARGET', 'LANG', 'LC_ALL', 'LC_CTYPE')
print(json.dumps({key: os.environ[key] for key in allow if key in os.environ}, sort_keys=True))
PYENV
cat > "$out/runtime-version.cpp" <<'CPP'
#include <iostream>
#include <modsecurity/modsecurity.h>
int main() { modsecurity::ModSecurity m; std::cout << m.whoAmI() << '\n'; }
CPP
g++ "$out/runtime-version.cpp" -I/usr/local/include -L/usr/local/lib -lmodsecurity -Wl,-rpath,/usr/local/lib -o "$out/runtime-version"
"$out/runtime-version"
sha256sum /usr/local/lib/libmodsecurity.so.3 Cargo.lock
python3 verification/unit-inventory/selection_crosswalk.py --output "$out/crosswalk"
# Archive authenticated by crosswalk before extracting. No archive hooks run.
tar xzf /opt/modsecurity-v3.0.17.tar.gz -C "$out"
p="$out/modsecurity-v3.0.17"
# Check all implementation/header source files in installed reference tree,
# excluding generated config and bundled dependency submodules absent in archive.
python3 - "$p" <<'PY'
from pathlib import Path
import sys
pristine = Path(sys.argv[1])
local = Path('/opt/modsecurity-3.0.17')
count = 0
for folder in ('src', 'test', 'headers'):
    for path in (pristine / folder).rglob('*'):
        if path.is_file():
            relative = path.relative_to(pristine)
            if path.read_bytes() != (local / relative).read_bytes():
                raise ValueError(f'reference source differs: {relative}')
            count += 1
print('archive-equal reference source files:', count)
PY
g++ -std=c++17 -DWITH_YAJL -DHAS_GETOPT -I"$p" -I"$p/test/common" \
  -I/opt/modsecurity-3.0.17 -I/opt/modsecurity-3.0.17/others -I/usr/local/include \
  "$p/test/unit/unit.cc" "$p/test/unit/unit_test.cc" "$p/test/common/custom_debug_log.cc" \
  -L/usr/local/lib -lmodsecurity -lyajl -pthread -Wl,-rpath,/usr/local/lib -o "$out/unit-pristine"
ldd "$out/unit-pristine"
CARGO_NET_OFFLINE=true cargo build --locked -p modsec-unit-replay
python3 - <<'PY'
import sys
sys.path.insert(0, 'verification/unit-inventory')
import run_reference
run_reference.build_runner()
PY
python3 verification/unit-inventory/php_harness_receipts.py --tree "$p" \
  --harness "$out/unit-pristine" --rust "$PWD/target/debug/modsec-unit-replay" \
  --native /tmp/modsec-reference-runner --output "$out/php"
python3 -m unittest discover -s verification/unit-inventory -p test_selection_crosswalk.py -v
python3 -m unittest discover -s verification/unit-inventory -p test_php_harness_receipts.py -v
