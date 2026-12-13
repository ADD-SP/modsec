#!/bin/sh
set -eu
cd "$(dirname "$0")"
c++ -std=c++17 -O2 -Wall -Wextra -Werror \
    $(pkg-config --cflags modsecurity) reference_capture.cpp \
    $(pkg-config --libs modsecurity) -o reference-capture
