#!/bin/bash
set -euxo pipefail
cd /tmp/severity-precedence-1300
pkg-config --modversion modsecurity
pkg-config --cflags --libs modsecurity
g++ --version
sha256sum /opt/modsecurity-v3.0.17.tar.gz
g++ -std=c++17 -Wall -Wextra -pedantic probe.cpp $(pkg-config --cflags --libs modsecurity) -o probe
ldd ./probe
./probe > results.txt
