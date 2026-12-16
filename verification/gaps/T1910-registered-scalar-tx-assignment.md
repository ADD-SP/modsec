# T1910 — registered scalar values in TX assignments

- **Category/status:** bounded feature addition; implementation and executable regressions present. Phase 1 work does not claim native-provider compatibility or native differential coverage.
- **Scope:** ordinary, non-chain `setvar:TX.name=%{REGISTERED}` assignment from a registered unkeyed scalar. Provider resolution is lazy at the assignment action; successful bytes remain available to later rules. Unknown names, absent values, empty values, invalid shapes and typed provider errors remain distinct. A failed resolution does not write the destination; earlier successful writes are retained. Provider collection/keyed forms and chain assignments are outside this route.
- **Reproduction:** `cargo test -p modsec --test registered_variable_logdata --locked`; `cargo test -p modsec --test setvar_request_macros --locked`.
- **Sources:** `crates/modsec/tests/registered_variable_logdata.rs` (`assignment_prototype` module) and `crates/modsec/tests/setvar_request_macros.rs`. Tests use only local synthetic fruit labels and borrowed request bytes; they exercise lazy reads, byte retention, missing/empty/unknown, ambiguity/error atomicity, ordering/replay and transaction isolation. No external traffic or real data.
- **Build:** `RUSTFLAGS='-D warnings' cargo build -p modsec --locked`.
- **Limitations:** executable regressions verify the Rust extension API and engine behavior only. They are not an independent native ModSecurity comparison and establish no native provider analogue.
