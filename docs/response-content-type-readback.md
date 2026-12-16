# `RESPONSE_CONTENT_TYPE` host readback

`Transaction::readback(b"RESPONSE_CONTENT_TYPE")` returns `None` before response headers are attached. Once attached it returns one scalar `VariableValue` (`key: None`), borrowing the effective token from the last case-insensitive `Content-Type` field. The token is the bytes before the first semicolon; whitespace is not trimmed. Missing or empty Content-Type in an attached header set is `Some` with one empty borrowed value. This is a host-only observation and does not execute a phase or change rule visibility. Other selector forms, including a colon suffix, retain the typed `UnsupportedSelector` error. Existing `RESPONSE_HEADERS` selectors remain unchanged.

## Measurements and boundaries

The focused Rust tests in `crates/modsec/tests/response_content_type_readback.rs` measure duplicate fields (last wins), `text/plain`-style ordinary parameter removal, fruit-labelled values, no header source vs attached-empty source, empty Content-Type, and leading/trailing token whitespace. They assert borrowed output and exact bytes. The existing native phase-3 public-client evidence is `verification/gaps/RESPONSE-CONTENT-TYPE-PHASE3-NATIVE.md` plus its `.cpp` and `.out`; it measures synthetic text/fruit media types and parameterized forms through native rules, not an equivalent host readback API. `RESPONSE-CONTENT-TYPE-WS-001.md` documents the prior paired whitespace measurement. These separate observations do not claim identical host APIs or broaden native conclusions to duplicate/empty host readback.

Run: `cargo test --locked -p modsec --test response_content_type_readback`.

The Rust API borrows from the caller-owned response-header bytes; it does not allocate a copy of the selected token. A scoped-thread test moves a transaction backed by a non-`'static` local header into a thread and reads it there, demonstrating the existing `Send` lifetime contract without extending the borrow. This is not a claim that `Transaction` is `Sync` or that native ModSecurity exposes this Rust host API. Rule-level phase availability and value projection are separate from this host-only readback.
