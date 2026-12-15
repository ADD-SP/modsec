# Connection-phase integration build regression

- Status: fixed locally; PR/integrated-main independent verification pending.
- Origin: integration of #685 (connection-phase dispatch) with #694 (retained
  message tag-byte observation); observed at `8cdffdee98ad4da33cc5b0ccfbb5770373a85217`.
- Reproduction: `RUSTFLAGS='-D warnings' cargo check --locked -p modsec`.
- Exact failure: `error[E0061]: this function takes 31 arguments but 30 arguments were supplied`
  at `crates/modsec/src/lib.rs:3961`; argument 29,
  `&mut Vec<Option<Vec<Vec<u8>>>>`, was missing at the phase-0 call to
  `evaluate::request_headers` (`evaluate.rs:232`, `message_tag_bytes`).
- Cause: phase-0 connection dispatch was not updated when the evaluator gained
  its retained tag-byte output parameter. This was a compile-time integration
  break, not evidence of differing phase-zero message semantics.
- Fix: thread the transaction-owned `message_tag_bytes` vector through that
  evaluator call, matching request-header and later-phase dispatch. No behavior
  is disabled or phase ordering changed.
- Regression: `connection_phase_preserves_tag_byte_observation_and_transaction_isolation`
  executes phase zero followed by a matching phase-1 tagged rule, checks the
  retained tag octets, and repeats in a fresh transaction to guard against
  cross-transaction leakage.
- Initial regression probe attempted to observe phase-zero SecAction tags;
  existing API contract only guarantees retained tag bytes for ordinary
  phase-1 messages, so the final KAT intentionally checks phase-1 tags after
  phase-zero processing instead.
