#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
out=verification/legacy-body-submission/results
mkdir -p "$out"
# Reuse the unchanged public-API native harness; no oracle instrumentation.
c++ -std=c++17 -Wall -Wextra -Werror verification/request-reject-phase/native.cpp -o /tmp/t2911-native $(pkg-config --cflags --libs modsecurity)
CARGO_NET_OFFLINE=true cargo build -p modsec --example legacy_body_submission --locked
python3 verification/legacy-body-submission/compare.py --self-test > "$out/comparator.txt"
failed=0
for control in reject partial detection off access-off phase-deny phase-deny-message; do
  cp verification/request-reject-phase/base.conf "$out/$control.conf"
  case $control in
    partial) sed -i 's/LimitAction Reject/LimitAction ProcessPartial/' "$out/$control.conf";;
    detection) sed -i 's/SecRuleEngine On/SecRuleEngine DetectionOnly/' "$out/$control.conf";;
    off) sed -i 's/SecRuleEngine On/SecRuleEngine Off/' "$out/$control.conf";;
    access-off) sed -i 's/SecRequestBodyAccess On/SecRequestBodyAccess Off/' "$out/$control.conf";;
    phase-deny-message) echo 'SecRule INBOUND_DATA_ERROR "@eq 1" "id:82795,phase:2,deny,status:418,log,msg:inbound-denial"' >> "$out/$control.conf";;
    phase-deny) echo 'SecRule INBOUND_DATA_ERROR "@eq 1" "id:82795,phase:2,deny,status:418"' >> "$out/$control.conf";;
  esac
  /tmp/t2911-native "$out/$control.conf" "$out/inputs.txt" > "$out/$control.native.raw"
  for origin in construction attach set; do
    # Existing strict set API does not accept Engine Off; covered by attach/construction.
    if [[ $control == off && $origin == set ]]; then continue; fi
    CARGO_NET_OFFLINE=true cargo run -q -p modsec --example legacy_body_submission --locked -- "$out/$control.conf" "$origin" > "$out/$control.$origin.rust.raw"
    if python3 verification/legacy-body-submission/compare.py "$out/$control.native.raw" "$out/$control.$origin.rust.raw" > "$out/$control.$origin.comparison.txt" 2>&1; then
      echo "$control/$origin: 5 actual pairs passed" >> "$out/comparator.txt"
    else
      failed=1
      echo "$control/$origin: DIFFERENCE (see comparison transcript)" >> "$out/comparator.txt"
    fi
  done
done
{
  rustc --version; cargo --version; cargo +nightly fmt --version
  c++ --version | head -1
  pkg-config --modversion modsecurity
  sha256sum /opt/modsecurity-v3.0.17.tar.gz
  git rev-parse HEAD
  printf 'CARGO_NET_OFFLINE=true\nRUSTFLAGS=%s\n' "${RUSTFLAGS-}"
} > "$out/environment.txt"

exit "$failed"
