# Inert host redirect/drop author evidence

This is bounded compatibility work, not an independent verdict or Gap closure.
All native calls use the pristine installed v3.0.17 public API. Destinations are
returned as inert strings, never fetched. No source instrumentation or original
fixture changes are used. No dependency or unsafe contract is changed.

```sh
cargo build -p modsec --example host_redirect_drop --locked
c++ -std=c++17 verification/host-redirect-drop/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/host-redirect-native
python3 verification/host-redirect-drop/run.py --native /tmp/host-redirect-native \
  --rust target/debug/examples/host_redirect_drop --output /tmp/host-redirect-pairs
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --execute-file actions.json --execute-file action-disruptive.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/host-originals
```

The fixed matrix compares load acceptance and host intervention presence,
status, disruption and destination bytes on 51 cases: ordinary/SecAction drop,
status fallback, explicit disruptive selection, absolute/scheme-relative/bare
redirect data, supported macros, empty/missing operands, invalid arguments,
engine modes, default status, and unchanged rule texts from the three original
counterexamples. That matrix uses a synthetic GET; it does not replace the full
original transactions. The paired original runner separately preserves exact
original transactions, assertions, source hashes and partial observation limits.
Its exit 1 denotes scored assertion failures, not necessarily host differences.
Full debug/error/audit text, complete disruptive messages and unexposed collection
state are not covered by the fixed matrix. Unsupported macros still reject;
arbitrary binary URL bytes are limited by the existing UTF-8 public API.

Raw outputs, inputs, manifests and toolchain provenance are archived with the PR.
