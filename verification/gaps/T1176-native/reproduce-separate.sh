#!/bin/bash
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra -Werror separate-client.cpp -o separate-client $(pkg-config --cflags --libs modsecurity)
for action in msg logdata tag; do
 ./separate-client "$PWD/$action.conf" > "$action.stdout" 2> "$action.stderr"
done
