# T-3393 configured Serial writer lifecycle scope

- Category: pending investigation; status: open, bounded evidence
- Scope: `RuleSet::with_configured_audit` Serial writer initialization, repeated
  transaction append, ruleset reopen, runtime write failure and shutdown.
- Found at: `04d8ded399161a5211772ee929da47e80fdf32ab`.
- Paired behavior: not established in this record. Existing Rust unit coverage
  exercises the configured writer, but is not an oracle comparison. No claim of
  v3.0.17 equivalence is made.
- Existing evidence: `crates/modsec/src/concurrent_audit.rs`, module
  `configured_tests`, includes `configured_serial_and_json_bytes_reopen_selection_and_idempotency`,
  `same_creation_instant_and_id_append_across_reopen`,
  `configured_serial_typed_serialization_and_write_errors_are_sticky`, and
  `configured_serial_initialization_authorization_and_json_errors`.
- Run: `cargo test -p modsec --lib concurrent_audit::configured_tests` at the
  follow-up revision; 13 passed, 0 failed (Rust configured-writer unit tests).
- Limits: this test set checks Rust's actual configured Serial path, not a
  standalone host sink. It does not itself execute unmodified `/usr/local`
  ModSecurity v3.0.17 against the same two transactions, does not establish
  native close-error behavior, and does not prove all lifecycle/error semantics.
- Disposition: removed the redundant public `SerialAuditSink`; retain this
  record open until a paired local v3.0.17 run establishes whether any specific
  lifecycle gap remains. Do not infer a generic defect from the removed adapter.
