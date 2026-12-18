# AUTH_TYPE rule-load and projection gap

- **ID:** AUTH-TYPE-LOAD-001
- **Category / status:** Functionality gap; partially implemented, independent paired revalidation pending.
- **Scope:** Loading `AUTH_TYPE` in a `SecRule` and resolving its authorization-scheme value.
- **Discovery SHA:** `07b76ff2d5808cec52640b539c8ffaf33022e773`.
- **Observed discrepancy:** REG observation #1419 recorded native acceptance/value `Basic` while Rust rejected the `AUTH_TYPE` target as unsupported. That archived observation is evidence of the original difference, not a fresh paired run.
- **Correction:** Engine now exposes the scheme token from the request Authorization header (without the remainder) and accepts it as a rule variable. A permanent rule-path regression loads a rule matching `Basic`, verifies a benign synthetic header sets transaction state, and verifies an absent header does not match.
- **Evidence / limits:** Regression source: `crates/modsec/tests/request_body_contracts/urlencoded_error.rs`, test `unrelated_missing_capability_and_syntax_errors_remain_distinct`. Targeted local Rust test checks load, phase-1 evaluation, and non-match. Header samples contain only a dummy scheme name and placeholder, not credentials. Native reduced-case comparison and independent verification are pending; do not treat this record as closed.
- **Reproduction:** `cargo test -p modsec --test request_body_contracts unrelated_missing_capability_and_syntax_errors_remain_distinct --locked`
- **Root cause:** `AUTH_TYPE` was absent from supported variable resolution and request-variable projection.
- **Task / PR:** T-2961 / #1430.
