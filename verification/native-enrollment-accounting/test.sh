#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
c++ -std=c++17 -Wall -Wextra -Werror verification/native-enrollment-accounting/probe.cpp \
  $(pkg-config --cflags --libs modsecurity) -lcrypto -o /tmp/modsec-native-enrollment-accounting
actual=$(/tmp/modsec-native-enrollment-accounting)
expected='load=10 groups_by_phase=0,1,2,0,0 chains=1 missing_ids=0 marker_placements=7 settings=On,77,;,Off,On'
if [ "$actual" != "$expected" ]; then
  printf 'known-answer mismatch\nexpected: %s\nactual:   %s\n' "$expected" "$actual" >&2
  exit 1
fi
printf '%s\n' "$actual"
profile=$(/tmp/modsec-native-enrollment-accounting --trusted-profile)
[ "$profile" = 'profile_preflight=ok bytes=2165 sha256=0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165' ] || { echo 'trusted profile KAT mismatch' >&2; exit 1; }
printf '%s\n' "$profile"
