#!/usr/bin/env bash
set -euo pipefail
p=/tmp/logging2120
before=2fc5c691b0d437336dee5658642154927083d941
after=ca995056bc08cea6a0d51015ed2d5db35fda1382
# The exact two commits must be available in /workspace. Extract artifact at /tmp.
for label in before after; do
 if [ ! -d "$p/$label-src/.git" ]; then
  git clone --shared --no-checkout /workspace "$p/$label-src"
  revision=$before; [ "$label" != after ] || revision=$after
  git -C "$p/$label-src" checkout --detach "$revision"
 fi
done
test "$(git -C "$p/before-src" rev-parse HEAD)" = "$before"
test "$(git -C "$p/after-src" rev-parse HEAD)" = "$after"
# Use existing identical physical files. Do NOT run create.py.
c++ -std=c++17 -Wall -Wextra -Werror "$p/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$p/native" >"$p/cpp-build.log" 2>&1
cp "$p/rust.rs" "$p/before-src/crates/modsec/examples/logging2120.rs"
cp "$p/rust-after.rs" "$p/after-src/crates/modsec/examples/logging2120.rs"
# Separate targets and no compiler wrapper avoid stale shared-artifact ambiguity.
CARGO_TARGET_DIR="$p/target-before" RUSTC_WRAPPER= cargo build --locked -p modsec --example logging2120 --manifest-path "$p/before-src/Cargo.toml" >"$p/rust-before-clean-build.log" 2>&1
python3 "$p/run-before.py"
CARGO_TARGET_DIR="$p/target-after" RUSTC_WRAPPER= cargo build --locked -p modsec --example logging2120 --manifest-path "$p/after-src/Cargo.toml" >"$p/rust-after-clean-build.log" 2>&1
python3 "$p/run-after.py"
python3 "$p/compare.py"
