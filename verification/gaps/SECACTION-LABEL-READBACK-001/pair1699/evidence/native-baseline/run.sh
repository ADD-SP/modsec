#!/bin/bash
set -eu
cd "$(dirname "$0")"
python3 generate.py
c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client
mkdir -p raw
: > statuses.tsv
while IFS= read -r case; do
 status=0
 ./client "fixtures/$case.conf" input.txt > "raw/$case.txt" 2>&1 || status=$?
 printf "%s\t%s\n" "$case" "$status" >> statuses.tsv
done < cases.txt
printf 'GET /fruit 1.1\nPOST /fruit 1.1\n' > lifecycle-input.txt
for state in absent empty apple; do
 for update in none constant; do
  case="$state-bare-match-$update"
  status=0
  ./client "fixtures/$case.conf" lifecycle-input.txt > "raw/lifecycle-$case.txt" 2>&1 || status=$?
  printf "lifecycle-%s\t%s\n" "$case" "$status" >> statuses.tsv
 done
done
