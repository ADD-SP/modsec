#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
c++ -std=c++17 -Wall -Wextra -Werror verification/native-enrollment-accounting/probe.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/modsec-native-enrollment-accounting
actual=$(/tmp/modsec-native-enrollment-accounting)
expected='load=9 effective_phase_counts=0,0,1,1,0 markers=7 chains=1 no_id=0 settings=On,On,Off,12345,23456'
if [ "$actual" != "$expected" ]; then
  printf 'known-answer mismatch\nexpected: %s\nactual:   %s\n' "$expected" "$actual" >&2
  exit 1
fi
printf '%s\n' "$actual"
