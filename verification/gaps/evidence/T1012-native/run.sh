#!/bin/sh
# Re-run the stored synthetic fixtures through the public v3.0.17 C++ API.
set -eu
cd "$(dirname "$0")"

version=$(pkg-config --modversion modsecurity)
if [ "$version" != 3.0.17 ]; then
  echo "expected modsecurity 3.0.17, got $version" >&2
  exit 1
fi

g++ -std=c++17 -Wall -Wextra -Werror client.cpp \
  $(pkg-config --cflags --libs modsecurity) -o client
mkdir -p reproduced
: > reproduced/exits.tsv
for config in fixtures/*.conf; do
  name=${config##*/}
  name=${name%.conf}
  set +e
  ./client "$config" inputs.txt >"reproduced/$name.txt" 2>&1
  status=$?
  set -e
  printf '%s\t%s\n' "$name" "$status" >> reproduced/exits.tsv
  grep -E '^(version=|load=|uri=|  id=)' "reproduced/$name.txt" >"reproduced/$name.retained"
done
python3 check_results.py reproduced out
python3 check_results.py --self-test out
echo "Replay and retained public observations match the checked-in v3.0.17 measurements"
