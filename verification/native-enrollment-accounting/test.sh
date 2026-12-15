#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
c++ -std=c++17 -Wall -Wextra -Werror verification/native-enrollment-accounting/probe.cpp \
  $(pkg-config --cflags --libs modsecurity) -lcrypto -o /tmp/modsec-native-enrollment-accounting
actual=$(/tmp/modsec-native-enrollment-accounting)
expected='load=10 groups_by_phase=0,1,2,0,0 chains=1 missing_ids=0 marker_placements=7 ids_sha256=aed98cac14c1a9ac601bf0e5d620ba9e41d0f367644e2765a6645b178cf469e1 settings=On,77,;,Off,On'
if [ "$actual" != "$expected" ]; then
  printf 'known-answer mismatch\nexpected: %s\nactual:   %s\n' "$expected" "$actual" >&2
  exit 1
fi
printf '%s\n' "$actual"
if /tmp/modsec-native-enrollment-accounting --arbitrary-path >/dev/null 2>&1; then
  echo 'unexpected argument was accepted' >&2
  exit 1
fi
printf '%s\n' 'negative_cli_kat=passed'
