#!/usr/bin/env bash
set -eu
rustc --version; cargo --version; python3 --version; uname -srm
printf 'Native pkg-config: '; pkg-config --modversion modsecurity
printf 'RUSTFLAGS used: -D warnings\nLC_ALL used: C\nTZ used: UTC\nCargo targets: /tmp/t1743-pair/target-before, /tmp/t1743-pair/target-after\n'
for v in before after; do
 printf '%s SHA: ' "$v"; git -C "/tmp/t1743-pair/$v" rev-parse HEAD
 printf '%s Cargo.lock: ' "$v"; sha256sum "/tmp/t1743-pair/$v/Cargo.lock"
 printf '%s tracked status: ' "$v"; git -C "/tmp/t1743-pair/$v" status --porcelain --untracked-files=no
 git -C "/tmp/t1743-pair/$v" diff --exit-code -- crates/modsec/src Cargo.lock
 done
(cd /tmp/t1743-native-study/fixtures; sha256sum -c SHA256SUMS) | tail -1
