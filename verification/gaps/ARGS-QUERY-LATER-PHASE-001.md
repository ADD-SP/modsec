# ARGS query visibility in response phases

- **Category/status:** semantic difference / fixed locally, independent confirmation pending
- **Scope:** URI-derived query argument ownership and visibility in phases 3–5 after request-body parsing
- **Observed on:** fixed main `27fcb170d2648adf8fcba062fe7966fd5b1eca76`; public issue #370 (7724557747)
- **Original supplied reproducer:** POST `/?color=amberf`, URL-encoded body `color=neutral`; execute phases 1 and 2, then a phase-3 `ARGS_GET:color` rule. Native v3.0.17 denies with status 416; Rust returned Continue after response headers.
- **Cause:** phase 1 parses URI query into transaction-owned `query_arguments`; phase 2 reconstructs the combined request argument view. Later phases previously passed the original `Request`, omitting those transaction-owned parsed query values. The form source itself remained in phase 2 and was not the missing value.
- **Reduced regression:** `crates/modsec/tests/request_fields.rs::uri_query_remains_visible_in_response_phases_after_form_processing`. It uses ordinary synthetic labels, reuses one ruleset for two fresh transactions, and checks phase 1/2 Continue followed by phase 3 deny status 416.
- **Controls / scope:** existing phase-1 and phase-2 query/form regressions remain in `request_fields.rs`; query parsing remains once per transaction and only borrowed field descriptors are rebuilt for later evaluation. An absent query leaves `query_arguments` unset; caller-provided query arguments remain on the original request and take precedence; form-only input does not synthesize a query source. Phase 4/5 use the same phase request builder, but this exact workflow's phase 4/5 behavior has not been independently compared with native.
- **Verification:** `cargo test --workspace --locked` passed on the implementation checkout (full output includes the new regression). Native re-execution and independent review remain pending; this record does not claim independent closure.
