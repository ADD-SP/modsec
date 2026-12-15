#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
g++ -std=c++17 header-candidate-count-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/header-candidate-count-native
/tmp/header-candidate-count-native header-candidate-count.rules pear
