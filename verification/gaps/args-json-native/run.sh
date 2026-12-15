#!/bin/sh
set -eu
cd "$(dirname "$0")"
c++ -std=c++17 -Wall -Wextra probe.cc $(pkg-config --cflags --libs modsecurity) -o probe
./probe > raw.txt 2> stderr.txt
