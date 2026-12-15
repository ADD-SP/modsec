#!/bin/sh
set -eu
cd /tmp/t917-native
pkg-config --modversion modsecurity
g++ -std=c++17 -Wall -Wextra -Werror client.cpp -o client $(pkg-config --cflags --libs modsecurity)
./client /tmp/t917-native/rules.conf > raw.txt 2>stderr.txt
./client /tmp/t917-native/rules.conf --without-connection > raw-without-connection.txt 2>stderr-without-connection.txt
python3 normalize.py

