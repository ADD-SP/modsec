#!/bin/bash
set -eu
# Clone a supplied repository containing BOTH exact revisions; never change product source.
repo=$1
root=$(pwd)
git clone --no-hardlinks --no-checkout "$repo" /tmp/t2119-before
git -C /tmp/t2119-before checkout --detach 2fc5c691b0d437336dee5658642154927083d941
git clone --no-hardlinks --no-checkout "$repo" /tmp/t2119-after
git -C /tmp/t2119-after checkout --detach 8dc6424c6481228d3602c8c0b61af107b84a8248
bash run.sh before /tmp/t2119-before 2fc5c691b0d437336dee5658642154927083d941
bash run.sh after /tmp/t2119-after 8dc6424c6481228d3602c8c0b61af107b84a8248
g++ -std=c++17 -O2 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2119-native
for f in cases/*.conf; do /tmp/t2119-native "$f" inputs.txt >"raw/$(basename "$f" .conf).native-after.txt" 2>&1; done
python3 verify-after.py
sha256sum -c fixture-sha256.txt
