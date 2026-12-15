# RESPONSE_CONTENT_LENGTH length semantics

- **Category/status:** functionality gap; implemented locally, pending independent review.
- **Scope/version:** T-571 implementation at the parent of this change; local paired observation against installed unmodified ModSecurity v3.0.17.
- **Expected/observed:** `RESPONSE_CONTENT_LENGTH` is an ordinary scalar rule target and reports the byte length of buffered response body, not the `Content-Length` header. It is phase-four-visible only when response-body processing is enabled and a body is supplied. Empty supplied data represents zero; omitted data is absent. The installed reference's synthetic `fruit` (5 bytes), `Content-Length: 999`, phase-four `@streq 5` rule returned intervention (`processResponseBody()` = 1), confirming body length rather than declared length. Rust regression covers this, empty/omitted body, disabled processing and phase-three invisibility.
- **Reproduction:** local only, using the installed public C++ API and pkg-config v3.0.17:

```sh
g++ -std=c++17 verification/probes/response_content_length.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/response_len && /tmp/response_len
```

The checked-in source builds a `RulesSet` with `SecRuleEngine On`, `SecResponseBodyAccess On`, phase-four rule `SecRule RESPONSE_CONTENT_LENGTH "@streq 5" "id:1,phase:4,deny,status:451"`; creates a public `Transaction`; submits synthetic `fruit`, with response header `Content-Length: 999`; and processes response headers/body. Expected and observed output: `1` (intervention). No live traffic or external target. The complete input and command are reproducible from a clean checkout with the supplied local v3.0.17 headers/library and `pkg-config` metadata.
- **Limits:** this focused probe did not characterize all native processing edge paths or errors; Rust tests exercise only enabled/disabled access, phase 3/4 visibility, empty/omitted input and declared-length disagreement.
- **Regression:** `crates/modsec/tests/response_content_length.rs`; command `cargo test -p modsec --test response_content_length --locked`.
