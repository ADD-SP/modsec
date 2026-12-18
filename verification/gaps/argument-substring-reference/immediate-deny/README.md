---
id: T2664-DENY-REASON-001
category: semantic-difference
status: implemented-pending-independent-confirmation
scope: existing supported match provenance on immediate deny message retention
found_at: e455c3896d8676feff5e6739f4a260fa61b47024
task: T-2666
related: ARGUMENT-SUBSTRING-REFERENCE-001
regression: crates/modsec/tests/message_logging/immediate_deny_reason.rs
independent_reverification: pending
---

# Immediate intervention retains the evaluated query reason

Fresh ordinary garden-label measurements through public APIs confirm a distinct
propagation bug, not a new origin-calculation issue. With `ARGS:FrUiT @contains
guava`, GET `/garden?fruit=ripeguava`, and `deny,status:409,log,t:none`, pristine
v3.0.17 retains `o4,5v18,9` in `m_rulesMessages`. Rust at the discovery revision
retains the message and denies with 409 but `message_match_reason(0)` is `None`.
The neighboring `pass` case retains and delivers the same reference in native.
The native **deny does not invoke the server-log callback**, including during
`processLogging`; preserving that absence is intentional, not lost delivery.

`cases.tsv` is the complete bounded ordinary fixture: mixed-case literal ARGS
key, one hit, repeated physical hits, neighboring pass, missed substring, empty
value and missing key. Two fresh transactions per ruleset check isolation.
`order.tsv` additionally places a continuing mint-label match before the deny
and a sage-label rule after it: native retains the first two references in order,
delivers only mint, and does not execute sage. Rust permanently asserts the same
message/context/occurrence ordering, callback association, intervention and reason
readback after logging. It separately tests an unsupported encoded origin and a
parser byte-limit error: no invented metadata, and no records after parser failure.

## Root cause and fix

The early deny return only called `method_streq_reason`, bypassing the existing
successful argument hit snapshots. A shared safe metadata projection now feeds
both early denial and continuing retention/delivery. It uses the same authentic
candidate identities, spans and existing reference ordering; no operator replay,
input hardcoding or status/action reordering. Existing header equality metadata
also follows this common projection, rather than being silently discarded by the
deny branch. No supported-origin gate is broadened. Unsupported paths remain
unsupported. Neither public observer signatures nor retention/delivery policies
change. `messages()` is the disruptive record view; `retained_messages()` remains
its documented ordinary-only channel and is not broadened by this fix.

## Evidence and reproduction

- `native.cpp`, `cases.tsv`, `order.tsv`: complete public client and inputs.
- `native.out`, `native-order.out`: native runtime identity, load results, stage
  returns, actual callbacks, reference/logdata readback, intervention and logging.
- `rust-before.out`: permanent reproducer failing on missing deny reason before fix.
- `rust-after.out`: corrected public API observations and three regression results.
- `versions.txt`: archive checksum, pkg-config/runtime identity, tool versions,
  library hash; all 494 archive `src/` and `headers/` files matched the installed
  source tree byte-for-byte. No source modification or instrumentation was used.

```sh
c++ -std=c++17 verification/gaps/argument-substring-reference/immediate-deny/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t2666-native
/tmp/t2666-native verification/gaps/argument-substring-reference/immediate-deny/cases.tsv
/tmp/t2666-native verification/gaps/argument-substring-reference/immediate-deny/order.tsv order
cargo test -p modsec --test message_logging --locked immediate_deny_reason -- --nocapture
```

The expected reference is the only manually transcribed comparison field; raw
native log lines retain their original nondeterministic unique IDs. Association
is kept per CASE/TX; no transaction identities are collapsed. This is not a full
rendered error-log comparison. No official/private corpus, external traffic,
security tests or instrumented native implementation was used. No dependencies
changed. Production impact is safe metadata projection only: no new, modified or
indirectly affected unsafe/FFI objects or contracts; no operator or FFI inputs,
resource lifetimes or thread invariants change. Exact-head check receipts and
inventory are recorded on the PR. Author comparisons are not independent
confirmation; neither this record nor the parent gap is closed.
