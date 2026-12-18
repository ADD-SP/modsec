#!/bin/sh
set -eu
cd "$(dirname "$0")"
c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/deny-capture-native
/tmp/deny-capture-native case.conf observer >native-deny.out
sed 's/deny,status:409/pass/' case.conf >/tmp/deny-capture-pass.conf
/tmp/deny-capture-native /tmp/deny-capture-pass.conf observer >native-pass.out
sed 's/,setvar:TX.1=clover//' case.conf >/tmp/deny-capture-unseeded.conf
/tmp/deny-capture-native /tmp/deny-capture-unseeded.conf observer >native-unseeded.out
sed 's/,capture//' case.conf >/tmp/deny-capture-disabled.conf
/tmp/deny-capture-native /tmp/deny-capture-disabled.conf observer >native-disabled.out
sed -e 's/,capture/,capture,setvar:TX.saved=%{TX.1}/' -e 's/msg:final,logdata:\x27one=\[%{TX.1}\]\x27/msg:final,logdata:\x27saved=[%{TX.saved}]\x27/' case.conf >/tmp/deny-capture-copy.conf
/tmp/deny-capture-native /tmp/deny-capture-copy.conf observer >native-copy.out
