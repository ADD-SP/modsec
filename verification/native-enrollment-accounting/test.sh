#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
c++ -std=c++17 -Wall -Wextra -Werror verification/native-enrollment-accounting/probe.cpp \
  $(pkg-config --cflags --libs modsecurity) -lcrypto -o /tmp/modsec-native-enrollment-accounting
actual=$(/tmp/modsec-native-enrollment-accounting)
expected='load=11 groups_by_phase=0,1,3,0,0 chains=2 missing_ids=0 marker_placements=7 marker_phase_counts=1,1,1,1,1,1,1 retained_members=7 standalone_groups=2 chain_members=2:1,3:1 ids_sha256=4396a0e3ba0c2853f4ee42a2e8863c0f4254aef8e6bb947ce64b04c249fd1b47 settings=On,77,;,Off,On'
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
