#!/usr/bin/env bash
# Narrow local loader experiment, not a suite runner. No environment capture.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
revision=$(git rev-parse HEAD)
out=${1:?Usage: reproduce.sh NEW-OUTPUT-DIRECTORY}
mkdir "$out"
out=$(cd "$out" && pwd)
fixture="$root/verification/secaction-numeric-framing"
printf '%s\n' "$revision" > "$out/revision.txt"
for variant in with without; do
    git worktree add --detach "$out/$variant" "$revision"
    cp "$fixture/load.rs" "$out/$variant/crates/modsec/examples/t2651_loading_control.rs"
done
# The control differs ONLY by disabling the SecAction production delta.
python3 - "$out/without/crates/modsec/src/lib.rs" <<'PY'
from pathlib import Path
import sys
p = Path(sys.argv[1])
s = p.read_text()
start = s.index('                // SecAction uses the same native action scanner as SecRule:')
end = s.index('                let recovered =', start)
s = s[:start] + '''                let action_text = action.actions.trim_matches('"').to_owned();
''' + s[end:]
p.write_text(s)
PY
diff -u "$out/without/crates/modsec/src/lib.rs" "$out/with/crates/modsec/src/lib.rs" > "$out/production-control.diff" || test "$?" = 1
c++ "$fixture/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native-client"
pkg-config --modversion modsecurity > "$out/reference-version.txt"
sha256sum /opt/modsecurity-v3.0.17.tar.gz > "$out/reference-source.txt"
for input in "$fixture/"*.conf; do
    name=$(basename "$input" .conf)
    "$out/native-client" "$input" > "$out/$name.native.txt"
    for variant in with without; do
        (cd "$out/$variant"; cargo run --locked -q -p modsec --example t2651_loading_control -- "$input") > "$out/$name.$variant.txt"
    done
done
for variant in with without; do
    status=0
    (cd "$out/$variant"; cargo test -p modsec --lib secaction_numeric_framing_tests::numeric_framing --locked) > "$out/$variant.tests.txt" 2>&1 || status=$?
    printf '%s\n' "$status" > "$out/$variant.tests.exit"
done
# Worktrees intentionally retained with exact test sources for inspection.
