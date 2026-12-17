# Ordinary memory debug: garden assignment/readback

Reference: unmodified `/usr/local` ModSecurity v3.0.17 (Linux), pkg-config
3.0.17. Release archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Assigned Rust baseline: `74714e10bf067f24efd3fb364777d8e05226130b`.

The brand-new client uses installed public C++ headers only. Trusted mapping:
`test/common/custom_debug_log.{h,cc}` overrides both `write` overloads and
`getDebugLogLevel()` (9); `test/regression/regression.cc` loads a debug threshold
before rules. This client uses that actual subclass mapping with the public
`RulesSet(DebugLog*)` constructor and no debug file. Inherited configured
thresholds still gate transaction calls. No runner execution, fixtures, other
program's debug output, source edits, instrumentation, or network traffic.
Only inert original synthetic garden labels and loopback address strings.

A first successful client run preceded all new Rust tests. The final client
adds the public RuleMessage callback into the same memory stream, rather than
using stderr fallback. It runs canonical connection/URI/headers/body/logging;
no response was supplied. Constructor messages have the supplied transaction
ID and empty URI before URI processing. All processing calls shown return 1.
All configurations load two rules. Native stderr was empty in the final run.

Both clients load `garden.conf` byte-for-byte, preceded identically by
`SecDebugLogLevel N\n` for N=0,4,9; default has no prefix. Rust additionally
selects its separate host observation threshold after load, because loading
numeric file metadata does not enable that Rust host API. All runs have no
file destination. GET/POST/GET reuse a ruleset, never a transaction.

```sh
pkg-config --modversion modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz
g++ -std=c++17 -Wall -Wextra -Werror verification/memory-garden-debug/native.cpp -o /tmp/T2622-native $(pkg-config --cflags --libs modsecurity)
/tmp/T2622-native verification/memory-garden-debug/garden.conf > /tmp/T2622-native.out
cargo test -p modsec --locked --test message_logging memory_garden -- --nocapture > /tmp/T2622-rust.out
python3 verification/memory-garden-debug/compare.py /tmp/T2622-native.out /tmp/T2622-rust.out
```

`native.out` is the raw in-memory callback stream plus explicit return values;
`rust-before.out` preserves the failing original predicate; `rust-after.out`
preserves the repaired public-API tests. The comparison checks all 12 labelled
transactions' ordered rule-result subset, thresholds, IDs and match outcomes.
Regression assertions separately verify phase boundary/result order, server
message order, retained rule IDs, TX readback, nolog, invalid host call order,
invalid config, fresh IDs and default no file. Opaque Rust IDs normalize by
ordinal; request/label values and rule IDs are not normalized. No timestamps
or random IDs are discarded from native output: IDs are supplied explicitly.

Measured mismatch and unresolved broader omissions are permanently indexed in
`verification/gaps/MEMORY-DEBUG-SETVAR-RESULT-001.md`. Scope is only ordinary
result diagnostics for pass/setvar rules. No complete native debug-stream,
response-phase, all-level, action/value trace or suite compatibility claim.
Native header/build definitions come from pkg-config; no extra ABI macros.
Production Rust never links this reference client.
