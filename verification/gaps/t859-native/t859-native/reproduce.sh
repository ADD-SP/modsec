#!/bin/sh
set -eu
cd /tmp/t859-native
export PKG_CONFIG_PATH=/usr/local/lib/pkgconfig
export LD_LIBRARY_PATH=/usr/local/lib
pkg-config --modversion modsecurity
g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client
./client /tmp/t859-native/rules.conf > reproduced.txt 2>reproduced-stderr.txt
cmp raw.txt reproduced.txt
