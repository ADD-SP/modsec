#!/bin/bash
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra -Werror client.cpp -o client $(pkg-config --cflags --libs modsecurity)
./client "$PWD/rules.conf"
