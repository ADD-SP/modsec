#!/bin/sh
set -eu
python3 generate.py
g++ -std=c++17 -Wall -Wextra -Werror client.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t1767-native-client
/tmp/t1767-native-client rules.conf >raw.txt 2>run.stderr
python3 normalize.py >assertions.txt
/tmp/t1767-native-client counts-copy.conf >counts-copy.raw.txt 2>counts-copy.stderr
python3 normalize-counts.py >counts-copy.assertions.txt
