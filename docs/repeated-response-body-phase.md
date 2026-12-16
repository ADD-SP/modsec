# Re-evaluating the response-body phase

`Transaction::process_response_body` remains once-only by default. Hosts that intentionally call the native v3 phase entry point repeatedly may call `reprocess_response_body`; it reuses the transaction's borrowed response input and current transaction state. It does not attach or modify bytes. This opt-in does not imply that phase five has a repeatable finalization contract; `process_logging` remains unchanged and once-only. Native repeated-call conformance (including hit/miss/fresh and later TX readback) remains an open verification item; see `verification/gaps/REPEAT-PHASE-LOG-001/REPORT.md`.

Run `cargo test --locked -p modsec --test phase_call_observer` for the focused Rust regression. The test checks the default-once behavior, explicit repeat with a TX increment and later phase-five readback, and borrowed source-byte preservation. This is Rust API regression evidence, not a native compatibility claim.
