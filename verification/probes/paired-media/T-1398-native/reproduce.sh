#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity) >build.stdout 2>build.stderr
for config in Reject ProcessPartial minimal; do
 for mode in each defer-p4 defer-p5; do
  ./native "$PWD/$config.conf" "$PWD/inputs.tsv" "$mode" >"$config.$mode.stdout" 2>"$config.$mode.stderr"
 done
done
cd original
g++ -std=c++17 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity) >build.stdout 2>build.stderr
for config in Reject ProcessPartial; do
 ./native "$PWD/$config.conf" "$PWD/T-1342-inputs.tsv" each >"$config.stdout" 2>"$config.stderr"
done

cd ..
# Byte-identical original inputs, runnable even without a repository checkout.
for config in Reject ProcessPartial; do
 ./native "$PWD/original/$config.conf" "$PWD/original/T-1342-inputs.tsv" each >"exact-repository-$config.stdout" 2>"exact-repository-$config.stderr"
done
python3 check-observations.py >check.stdout 2>check.stderr
