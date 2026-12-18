#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
g++ -std=c++17 -Wall -Wextra -Werror verification/request-reject-phase/native.cpp -o /tmp/t2779-native $(pkg-config --cflags --libs modsecurity)
for control in reject partial detection off access-off; do
  cp verification/request-reject-phase/base.conf /tmp/t2779-$control.conf
  case $control in
    partial) sed -i 's/LimitAction Reject/LimitAction ProcessPartial/' /tmp/t2779-$control.conf;;
    detection) sed -i 's/SecRuleEngine On/SecRuleEngine DetectionOnly/' /tmp/t2779-$control.conf;;
    off) sed -i 's/SecRuleEngine On/SecRuleEngine Off/' /tmp/t2779-$control.conf;;
    access-off) sed -i 's/SecRequestBodyAccess On/SecRequestBodyAccess Off/' /tmp/t2779-$control.conf;;
  esac
  /tmp/t2779-native /tmp/t2779-$control.conf /tmp/t2779-fixtures > verification/request-reject-phase/$control.raw.txt
done
cargo test -p modsec --test request_body_contracts reject_submission --locked --offline -- --nocapture
