#!/bin/bash
set -eu
root=$(cd "$(dirname "$0")"; pwd)
repo=${1:-/workspace}
# Worktree paths must not already exist. This does not edit the primary checkout.
git -C "$repo" worktree add --detach /tmp/pair1699-current a4147a006766c2c12ec2142171c42f9187059b43
git -C "$repo" worktree add --detach /tmp/pair1699-prior 63cd645f76700a19b2e228406216653e611689d5
for kind in current prior; do cp "$root/pair1699.rs" "/tmp/pair1699-$kind/crates/modsec/examples/pair1699.rs"; done
c++ -std=c++17 -Wall -Wextra -Werror "$root/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/pair1699-native
# Full unchanged-native baseline reproduction, in this scratch bundle only:
(cd "$root/native-baseline"; ./run.sh; python3 summarize.py)
"$root/run.sh"
python3 "$root/normalize.py"
