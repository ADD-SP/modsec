# T-3033 bounded stage-execution reproduction

## Evidence and scope

The read-only T-2981 artifact `7a3ae3ff-8acb-4210-b879-4f020610e084` was downloaded and SHA-256 checked (`3febcee3782b833d37e09e78436201e3b92f00772e3ca7f66e05f828e77d72ca`). Its `reg-pairs/results.jsonl` is 780 JSONL records with actual engine observations in `sides.native.actual` and `sides.rust.actual`; the Rust result has an explicit `kind`, attempted/completed/failed/skipped stages and structured error observation. Counts from this data: 742 native `execution`, 34 native `load_rejection`; Rust 440 `acceptance`, 117 `rejection`, 204 `load_rejection`, 15 `stage_execution_error`; four records did not contain both parsed side results. The 15 stage failures divided into 4 request-header Regex, 4 request-body Regex, and 7 request-body State errors. This is a stage result classification, not process exit-code counting. The baseline families included runtime regex failures, unavailable multipart macro expansion, and XML state errors; other owners cover unrelated issue families.

## Reproduction

On the integrated checkout, the source-file-bounded replay used unchanged original fixtures and public APIs; it did not run the complete suite:

```sh
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
python3 verification/modsecurity-regression/paired.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --execute-file operator-rx.json --execute-file operator-rxGlobal.json \
  --execute-file variable-MULTIPART_STRICT_ERROR.json --execute-file variable-XML.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/T3033-bounded
```

It paired 46 cases across the four selected original files. Exactly one Rust stage execution error remained: `operator-rx.json#9`, request-body stage, `TransactionError::Regex` compile error (PCRE2 code 114, offset 20, missing closing parenthesis). Its original rules are `SecRuleEngine On`, followed by `SecRule ARGS:subject "@rx %{ARGS:patt}" "id:4001,phase:2,pass"`; the fixture expands the transaction parameter to an invalid regex. Pristine v3.0.17 completed all seven native observations (connection, URI, request headers/body, response headers/body, logging), HTTP 200. Rust completed request headers and stopped request body, skipping later stages.

The fix classifies only PCRE compile errors from dynamically expanded `@rx`/`@rxGlobal` operands as an operator non-match. Matching/runtime errors and regex errors from other features remain structured transaction errors. The regression exercises both operators, confirms invalid patterns do not match, later same-phase rules still execute, and a subsequent transaction remains independent.

## Recheck

After the fix, the same bounded command was run to `/tmp/T3033-after`: 46 paired, zero `stage_execution_error`. For `operator-rx.json#9`, Rust now reports acceptance with HTTP 200 and continues all applicable stages; native/Rust phase-intervention and HTTP status comparisons are `same`. The overall paired command still exits 1 because the existing original expected-result assertion is not satisfied on the Rust side; this work claims only correction of the stage execution divergence, not full fixture compatibility. Exact selected-case inputs/actuals are in `operator-rx-case.json`.

Checks: `cargo test -p modsec --test phase1 --locked --offline` (131 passed); `cargo test -p modsec --test phase1 three_independent_transactions --locked --offline` (passed); clean-container `cargo test -p modsec --test phase1 malformed_expanded_regex_does_not_abort_phase_execution --locked --offline` (passed); `cargo clippy -p modsec --test phase1 --locked --offline -- -D warnings` (passed); `cargo +nightly fmt --all -- --check` (passed). The clean container initially lacked `json-event-parser` in offline cache; rerun locked with network fetched locked packages and built/tested cleanly. A production build and bounded reference replay were also run offline. No unsafe or FFI code changed.

## Limits

The earlier archive's other 14 stage-error records were not all present on the integrated checkout's bounded replay, and this PR does not claim fixes for their families. Multipart/XML stage errors and any remaining fixture assertion differences remain outside this fix. Host-visible debug/error/audit details are not claimed equivalent. No raw external traffic or external side effects were involved.
