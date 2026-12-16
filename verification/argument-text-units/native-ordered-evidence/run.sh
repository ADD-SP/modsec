#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
mkdir -p raw
client=$(mktemp /tmp/ordered-default-client.XXXXXX)
trap 'rm -f "$client"' EXIT
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o "$client" >raw/build.stdout 2>raw/build.stderr
run() {
 name=$1; method=$2; uri=$3; shift 3
 printf '%q ' "$client" "$method" "$uri" "$@" >"raw/$name.command"; printf '\n' >>"raw/$name.command"
 set +e
 "$client" "$method" "$uri" "$@" >"raw/$name.stdout" 2>"raw/$name.stderr"
 status=$?
 set -e
 printf '%s\n' "$status" >"raw/$name.status"
}
run sequential-middle PEAR '/fruit?fruit=PEAR' fixtures/on.conf fixtures/before.conf fixtures/default.conf fixtures/after.conf
run sequential-first PEAR '/fruit?fruit=PEAR' fixtures/on.conf fixtures/default.conf fixtures/before.conf fixtures/after.conf
run sequential-last PEAR '/fruit?fruit=PEAR' fixtures/on.conf fixtures/before.conf fixtures/after.conf fixtures/default.conf
run no-default PEAR '/fruit?fruit=PEAR' fixtures/on.conf fixtures/before.conf fixtures/after.conf
run inline-middle PEAR '/fruit?fruit=PEAR' fixtures/inline.conf
run concatenated-first PEAR '/fruit?fruit=PEAR' fixtures/concatenated.conf
run default-only PEAR '/fruit?fruit=PEAR' fixtures/on.conf fixtures/default.conf
run inherited-lower-explicit-trim ' PEAR ' '/fruit?fruit=%20PEAR%20' fixtures/on.conf fixtures/default.conf fixtures/explicit-trim.conf
run explicit-trim-before-default ' PEAR ' '/fruit?fruit=%20PEAR%20' fixtures/on.conf fixtures/explicit-trim.conf fixtures/default.conf
run inherited-trim-explicit-lower ' PEAR ' '/fruit?fruit=%20PEAR%20' fixtures/on.conf fixtures/default-trim.conf fixtures/explicit-lower.conf
run trim-control-no-default ' PEAR ' '/fruit?fruit=%20PEAR%20' fixtures/on.conf fixtures/explicit-trim.conf
run lower-control-no-trim ' PEAR ' '/fruit?fruit=%20PEAR%20' fixtures/on.conf fixtures/default.conf fixtures/before.conf
run explicit-trim-lower ' PEAR ' '/fruit?fruit=%20PEAR%20' fixtures/on.conf fixtures/default.conf fixtures/explicit-trim-lower.conf
run explicit-lower-trim ' PEAR ' '/fruit?fruit=%20PEAR%20' fixtures/on.conf fixtures/default.conf fixtures/explicit-lower-trim.conf
run inherited-lower-trim ' PEAR ' '/fruit?fruit=%20PEAR%20' fixtures/on.conf fixtures/default-lower-trim.conf fixtures/before.conf
run inherited-trim-lower ' PEAR ' '/fruit?fruit=%20PEAR%20' fixtures/on.conf fixtures/default-trim-lower.conf fixtures/before.conf
run explicit-none PEAR '/fruit?fruit=PEAR' fixtures/on.conf fixtures/default.conf fixtures/explicit-none.conf
run on-first PEAR '/fruit?fruit=PEAR' fixtures/on.conf fixtures/default.conf fixtures/off.conf fixtures/after.conf
run off-first PEAR '/fruit?fruit=PEAR' fixtures/off.conf fixtures/default.conf fixtures/on.conf fixtures/after.conf
run duplicate-separate PEAR '/fruit?fruit=PEAR' fixtures/on.conf fixtures/default.conf fixtures/default.conf fixtures/after.conf
run duplicate-inline PEAR '/fruit?fruit=PEAR' fixtures/duplicate-inline.conf
run invalid-transform PEAR '/fruit?fruit=PEAR' fixtures/on.conf fixtures/invalid-transform.conf
run mixed-case PeAr '/fruit?fruit=PeAr' fixtures/on.conf fixtures/before.conf fixtures/default.conf fixtures/after.conf
run absent-argument PEAR '/fruit' fixtures/on.conf fixtures/before.conf fixtures/default.conf fixtures/after.conf
run empty-argument PEAR '/fruit?fruit=' fixtures/on.conf fixtures/before.conf fixtures/default.conf fixtures/after.conf
