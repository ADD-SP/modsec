#!/bin/bash
set -eu
cd "$(dirname "$0")"
: > raw/status.tsv
for conf in fixtures/*.conf; do
 name=$(basename "$conf" .conf)
 for client in native rust-before; do
  set +e
  bin/$client "$conf" transactions.tsv > "raw/$name.$client.stdout" 2> "raw/$name.$client.stderr"
  status=$?
  set -e
  printf '%s\t%s\t%s\n' "$name" "$client" "$status" >> raw/status.tsv
 done
done
