#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
TMP=${TMPDIR:-/tmp}/juniper-reference-check.$$
VERSION=$(pkg-config --modversion modsecurity)
[ "$VERSION" = "3.0.17" ] || {
    echo "expected ModSecurity 3.0.17, found $VERSION" >&2
    exit 2
}
mkdir -p "$TMP"
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

cargo run --quiet --manifest-path "$ROOT/Cargo.toml" -- \
    --seed 7 --count 4 --mode foundation >"$TMP/foundation.jsonl"
cargo run --quiet --manifest-path "$ROOT/Cargo.toml" -- \
    --seed 991737 --count 512 --mode mutation >"$TMP/mutation.jsonl"
cargo run --quiet --manifest-path "$ROOT/Cargo.toml" -- \
    --seed 24301 --count 512 --mode combination >"$TMP/combination.jsonl"
cargo run --quiet --manifest-path "$ROOT/Cargo.toml" -- \
    --seed 62912 --count 512 --mode grammar >"$TMP/grammar.jsonl"
python3 - "$TMP" <<'PY'
import json
import pathlib
import sys

directory = pathlib.Path(sys.argv[1])
for profile in ("foundation", "mutation", "combination", "grammar"):
    for index, line in enumerate((directory / f"{profile}.jsonl").open()):
        case = json.loads(line)
        assert case["v"] == 1
        assert isinstance(case["id"], str) and isinstance(case["rules"], str)
        assert isinstance(case["transactions"], list)
        if profile == "mutation":
            assert case["transactions"], "mutation candidate lacks transaction context"
        if profile == "combination":
            assert len(case["transactions"]) == 1
        (directory / f"{profile}-{index}.rules").write_text(case["rules"])
PY

g++ -std=c++17 -Wall -Wextra -Werror \
    "$ROOT/reference-loader-check.cpp" $(pkg-config --cflags --libs modsecurity) \
    -o "$TMP/loader"
g++ -std=c++17 -Wall -Wextra -Werror \
    "$ROOT/reference-smoke.cpp" $(pkg-config --cflags --libs modsecurity) \
    -o "$TMP/smoke"
g++ -std=c++17 -Wall -Wextra -Werror \
    "$ROOT/reference-batch.cpp" $(pkg-config --cflags --libs modsecurity yajl) \
    -o "$TMP/batch"

"$TMP/loader" "$TMP"/mutation-*.rules >"$TMP/mutation.tsv" 2>"$TMP/mutation.summary"
cat "$TMP/mutation.summary"
grep -qx 'accepted=342 rejected=170 total=512' "$TMP/mutation.summary"
python3 - "$TMP" <<'PY'
import json
import pathlib
import sys

directory = pathlib.Path(sys.argv[1])
results = {}
for row in (directory / "mutation.tsv").read_text().splitlines():
    filename, result = row.split("\t")
    results[int(pathlib.Path(filename).stem.rsplit("-", 1)[1])] = result
for index, line in enumerate((directory / "mutation.jsonl").open()):
    rules = json.loads(line)["rules"]
    result = results[index]
    if "@rx [" in rules or "invalidAction" in rules:
        assert result == "rejected", f"malformed mutation {index} was {result}"
    elif "id:" in rules.splitlines()[2]:
        assert result == "accepted", f"valid node mutation {index} was {result}"
PY
"$TMP/loader" "$TMP"/combination-*.rules >"$TMP/combination.tsv" 2>"$TMP/combination.summary"
grep -qx 'accepted=512 rejected=0 total=512' "$TMP/combination.summary"
"$TMP/loader" "$TMP"/grammar-*.rules >"$TMP/grammar.tsv" 2>"$TMP/grammar.summary"
grep -qx 'accepted=512 rejected=0 total=512' "$TMP/grammar.summary"
"$TMP/batch" "$TMP/combination.jsonl" >"$TMP/combination-observed.tsv"
test "$(wc -l <"$TMP/combination-observed.tsv")" -eq 512
grep -q 'load=accepted.*tx0=' "$TMP/combination-observed.tsv"
