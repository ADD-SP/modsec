#!/bin/sh
set -eu
c++ -Wall -Wextra -Werror "$(dirname "$0")/probe.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/tx-destination-native-probe
/tmp/tx-destination-native-probe "$(dirname "$0")/rules.conf"
