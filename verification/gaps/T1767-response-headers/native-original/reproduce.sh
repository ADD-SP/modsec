#!/bin/sh
set -eu
python3 generate.py
g++ -std=c++17 -Wall -Wextra -Werror client.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t1767-native-client
/tmp/t1767-native-client rules.conf >raw.txt 2>run.stderr
python3 normalize.py >assertions.txt
