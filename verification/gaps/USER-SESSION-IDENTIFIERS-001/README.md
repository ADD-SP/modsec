# USERID / SESSIONID selected by setuid and setsid

Status: targeted runtime behavior corrected; official full fixture harness comparison remains incomplete.

## Evidence and scope

The assigned native fixtures are `/opt/modsecurity-3.0.17/test/test-cases/regression/action-setuid.json`, `variable-SESSIONID.json`, and `variable-USERID.json` (local official v3.0.17 source). They use runtime macro arguments, then observe SESSIONID/USERID in a later rule. The native implementations in `src/actions/set_sid.cc` and `src/actions/set_uid.cc` evaluate their stored macro string at execution and assign the expanded value to the transaction variable.

Rust already expanded setuid at execution, while setsid used its raw compiled bytes. Thus `setsid:%{REQUEST_HEADERS:X-session}` reported the literal macro in SESSIONID; this was an engine execution gap, not a parser rejection. The fix expands setsid with the same transaction macro expansion routine before setting the session binding and synthetic SESSIONID. It adds no synchronization; the existing binding/store mechanism is reused. Permanent test uses one compiled ruleset, two simultaneously live transactions with distinct header values, and checks downstream logdata for each USERID and SESSIONID.

## Verification

- Targeted: `cargo test -p modsec --test request_count readback::setuid -- --nocapture` (passed after fix; includes shared-ruleset isolation test).
- Existing setsid tests: `cargo test --locked -p modsec --test request_count readback::setsid -- --nocapture` (2 passed after fix).
- Workspace regression: `cargo test --workspace --locked` (passed).
- Formatting: `cargo +nightly fmt --all -- --check` (passed).
- Clippy: `cargo clippy --locked -p modsec -- -D warnings` (passed).
- Native source confirms expansion and per-transaction variable assignment. Full official fixture execution against both public APIs was not completed in this report; no claim of full fixture parity is made.

## Limits

This change addresses macro expansion for setsid and transaction-local observations only. Persistent SESSION/USER collection operations, expiration, locking/performance, and all native fixture assertions are outside the verified scope. The native fixture's debug-log text and cross-request collection effects are not covered by the new Rust test.
