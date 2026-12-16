#!/usr/bin/env bash
# Source-only reproduction. Build output is outside the archived study directory.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
fixtures=${1:-"$here/fixtures"}
python3 "$here/generate.py" "$fixtures" > "$here/generate.stdout"
g++ -std=c++17 -Wall -Wextra -Werror "$here/probe.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t1743-native-probe > "$here/build.stdout" 2> "$here/build.stderr"
/tmp/t1743-native-probe "$fixtures/manifest.tsv" > "$here/native.stdout" 2> "$here/native.stderr"
python3 "$here/validate.py" "$here/native.stdout" > "$here/validation.stdout"
