# Authorized official UNIT operator slice

`replay_authorized_slice.py` is a verification-only entry point for precisely
12 existing official UNIT occurrences: `detectSQLi` and `detectXSS` ordinals
0–2, and `rx` and `rxGlobal` ordinals 8, 11, and 12. It authenticates fixture
files against `verification/unit-inventory/sources.json`, preserves their
original zero-based ordinals and expected predicates, and invokes the paired
local reference and Rust bridges. It creates no cases, performs no network
requests, and writes no fixture text or raw bridge receipts. The output
contains source hashes and actual per-side match/assertion results only.

Example (from the repository root, with the official offline reference
installation available):

```sh
cargo build --offline --locked -p modsec-unit-replay
g++ -std=c++17 -Wall -Wextra -Werror -Wno-unused-parameter \
  -isystem /opt/modsecurity-3.0.17 \
  -isystem /opt/modsecurity-3.0.17/test/common -isystem /usr/local/include \
  verification/unit-replay/paired_operators_native.cpp \
  /opt/modsecurity-3.0.17/test/common/custom_debug_log.cc \
  -L/usr/local/lib -lmodsecurity -Wl,-rpath,/usr/local/lib -o /tmp/unit-native
python3 verification/unit-replay/replay_authorized_slice.py \
  --output /tmp/unit-slice --rust target/debug/modsec-unit-replay \
  --native /tmp/unit-native
```

The ordinary operator Known Answer controls remain separate from official UNIT
coverage. They verify both bridge framing and representative positive,
negative, capture, and empty-input behavior. A paired observation is not a
claim of complete engine compatibility.

## Unsafe scope (§6.4)

The Rust bridge now reaches the existing `modsec::detector::detect_sqli` and
`modsec::detector::detect_xss` wrappers through public rule loading and
evaluation. Those two wrappers call the project's existing libinjection C
ABI; neither their implementation nor their safety contract is modified here.
They are the directly affected project-authored unsafe functions for this
route and need independent Safety Agent evidence at the published head. The
Rust changes in `verification/unit-replay/src/paired_operators.rs` are safe
code; no unsafe block or `unsafe impl` is added or modified. The C++ reference
bridge change is test-only and does not introduce a Rust unsafe object. This
scope statement is not a safety proof.
