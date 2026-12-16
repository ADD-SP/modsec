#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native
./native sequence.conf methods.txt >sequence.raw 2>sequence.stderr
./native empty-sequence.conf empty-methods.txt >empty-sequence.raw 2>empty-sequence.stderr
./native literal-sequence.conf literal-methods.txt >literal-sequence.raw 2>literal-sequence.stderr
for x in empty-declaration omitted-equals unterminated-macro empty-macro missing-rhs-name unsupported-macro initial-empty-assignment; do
 ./native "$x.conf" methods.txt >"$x.raw" 2>"$x.stderr"
done
python3 decode.py >decoded.txt
