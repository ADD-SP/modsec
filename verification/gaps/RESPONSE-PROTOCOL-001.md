# RESPONSE-PROTOCOL-001

- Category: missing rule variable (resolved in this change)
- Status: fixed locally; independent review and native re-verification pending
- Scope: `RESPONSE_PROTOCOL` scalar target, visibility in response-header phase only
- Discovery: T-430 / PR #267 at `0551c69f`; source diagnostic was recorded in PR comment `7719647368`.
- Prior measured discrepancy: the native v3.0.17 public-API probe accepted/evaluated `RESPONSE_PROTOCOL`, while the integrated Rust regression only asserted a load-time `unsupported variable` error and separately tested the host accessor. Thus that regression did not establish rule-variable behavior. Preserve comment `7719647368` as provenance for the original measurement; this record does not claim an independent repeat of that probe.
- Fix: resolve the borrowed protocol token as a scalar and suppress it outside phase 3. Regression distinguishes `HTTP/1.1` and `HTTP/2`, checks response-phase match, absent value and transaction isolation, verifies phase-one invisibility and retains malformed-syntax rejection plus the host accessor assertion.
- Evidence/limits: `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo +nightly fmt --all -- --check` passed on the published final head per submission evidence; a clean-checkout targeted `cargo test -p modsec --test ported_phase_behaviors --locked` independently passed (27/27). Native v3.0.17 re-comparison remains pending; synthetic local values only, no corpus or external traffic.
