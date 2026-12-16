# T-1971: structured request-header equality reason

## Before / counterexample

Public PR #871 discussion item #7781764370 records the reduced rule `REQUEST_HEADERS:X-Label @streq kiwi`, ID 196302, ordinary `phase:5,pass,log`. On its measured main SHA `d4f22bffccf9084218b6bf12dad6f06e1b3acda7`, native retained `m_match` says `Operator StrEq`, operand `kiwi`, selected variable `REQUEST_HEADERS:X-Label`, value `kiwi`; its native `m_reference` was `v36,4`. The parallel Rust retained record had correct message/context/origin but `message_match_reason(index) == None`. This is the documented pre-change counterexample, not a claim that numeric native reference positions can be reproduced. Its rule/source and full raw evidence are in that public discussion item.

## After: bounded paired observation

`shared.conf` and `input.tsv` are the exact same physical files read by the clients. They contain only benign synthetic `X-Label` values `kiwi` and `plum`; no outside traffic, callbacks, instrumentation, security rules, real policies or external sinks. One phase-five pass/log rule is loaded. Each client runs ordinary phases and phase-five logging, in input order, with a fresh transaction per row.

Installed native library: `pkg-config --modversion modsecurity` = `3.0.17`; `ModSecurity::whoAmI()` = `ModSecurity v3.0.17 (Linux)`. `/usr/local/lib/libmodsecurity.so` SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`. Compiler: C++ `Debian 14.2.0-19`. Rust/Cargo: `rustc 1.100.1 (20ddd0171 2026-11-25)`, Cargo `1.100.1 (3acc79c0c 2026-11-05)`. Rust source is compiled against the checked-out workspace API, not an archived executable.

Commands (from repository root; temporary manifest uses `modsec = { path = "$PWD/crates/modsec" }`, copying root `Cargo.lock`):

```sh
c++ -std=c++17 /tmp/t1971/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1971/native
/tmp/t1971/native /tmp/t1971/shared.conf /tmp/t1971/input.tsv > native.out 2> native.err
RUSTFLAGS='-D warnings' cargo run --quiet --offline --manifest-path /tmp/t1971/Cargo.toml -- /tmp/t1971/shared.conf /tmp/t1971/input.tsv > rust.out 2> rust.err
```

Observed order: `kiwi` then `plum`. Native has one retained message for kiwi, none for plum; native `m_match` identifies the exact operator/operand/variable/value and `m_reference=v29,4` for this reduced fixture. Rust returns `Continue`, exposes `RequestHeaderEquals` with exact selected key identity and byte arrays for matched and expected `kiwi`, and has no message for plum. Rust runtime stderr is 0 bytes; native's existing passive default diagnostic is 489 bytes (captured unchanged in `native.err`). This confirms no Rust-core printing was introduced. Native reference IDs differ from the fuller public example because the reduced request has fewer selected header fields; the numeric reference is not a source span and is intentionally not synthesized in Rust.

Raw ordered output, stderr, source, shared physical rule and input are retained beside this report. Hashes can be regenerated with `sha256sum *`. This paired run is finite and narrow; it does not establish parity for other operators, transformed/chain rules, all duplicate matches, multiple phases beyond ordinary pre-phase-5 execution, concurrent transactions, or full logging/finalization behavior. Permanent API regression is `crates/modsec/tests/rule_messages.rs::request_header_equality_reason_tracks_the_successful_literal_candidate`.
