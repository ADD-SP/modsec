# Response-header count readback

`Transaction::response_headers_count()` is a Rust-only, read-only host accessor for the number of response-header entries supplied to the transaction. It returns `None` when no response headers are attached and `Some(0)` for an attached empty collection. Duplicate names and empty-valued entries each count as one entry. The accessor preserves the borrowed input and does not run a phase; attach late response headers before `process_response_headers()` as usual.

This scalar host API is deliberately not a `Transaction::readback` selector: `readback(b"RESPONSE_HEADERS_COUNT")` continues to return the exact unsupported-selector error. It is also not a rule-facing selector. Paired testing with public, unmodified native ModSecurity v3.0.17 found that both `RESPONSE_HEADERS_COUNT` and `&RESPONSE_HEADERS_COUNT` are rejected in rules. The Rust engine currently accepts the former bare spelling, a pre-existing rule-load compatibility difference; no native rule parity is claimed. Do not infer rule behavior from this host accessor or shared spelling.

Run `cargo test --locked -p modsec --test response_headers_count_readback` for absence, attached-empty, duplicate/empty-value counting, borrowed identity, keyed header readback, and unsupported-selector checks.
