#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
c++ -std=c++17 -Wall -Wextra -Werror verification/native-enrollment-accounting/probe.cpp \
  $(pkg-config --cflags --libs modsecurity) -lcrypto -o /tmp/modsec-native-enrollment-accounting
actual=$(/tmp/modsec-native-enrollment-accounting)
expected='load=10 groups_by_phase=0,1,2,0,0 chains=1 missing_ids=0 marker_placements=7 ids_sha256=f9115be97c1790ddced24e179cf606cbbdff63a79a7d81813786529f6edc5a6d settings=On,77,;,Off,On'
if [ "$actual" != "$expected" ]; then
  printf 'known-answer mismatch\nexpected: %s\nactual:   %s\n' "$expected" "$actual" >&2
  exit 1
fi
printf '%s\n' "$actual"
profile=$(/tmp/modsec-native-enrollment-accounting --trusted-profile)
[ "$profile" = 'profile_loaded=854 unique_nonmarkers=637 chains=57 missing_ids=0 marker_placements=217 groups_by_phase=0,0,182,294,43 ids_sha256=85aa0bed2c747ff8e89e0179c763b4fbd0999f17a0544b21f756a3d8bfacadf9 settings=On,On,13107200,131072,On' ] || { echo 'trusted profile KAT mismatch' >&2; exit 1; }
printf '%s\n' "$profile"
if /tmp/modsec-native-enrollment-accounting --arbitrary-path >/dev/null 2>&1; then
  echo 'unexpected argument was accepted' >&2
  exit 1
fi
printf '%s\n' 'negative_cli_kat=passed'
