# T2724-COMBINED-ARGS-APPENDED-CONTEXT-001

- Category: semantic difference.
- Status: implemented; independent verification pending, not closed.
- Discovery revision: 789a3bab1fcbd8ccd76cfa7d60cbcd0eb8f50596 (T-2713).
- Reproduced baseline: clean bf61480a6a58eea5d512fc8faf834f632f78112b.
- Integrated baseline: 4bff7b2dfb254bfbd2fd28c54f1949606c565c62.
- Task: T-2724. PR: [#1314](https://github.com/ADD-SP/modsec/pull/1314).
- Scope: ordinary positive phase-one query-only combined ARGS name patterns
  with appended target selectors. No chain/multiMatch/body compatibility claim.
- Counterexample: inputs/ARGS-1-literal.conf and /f?birch_a=bronze in
  verification/combined-args-append/. Native accepts, callback/retained logdata
  ARGS:birch_a~bronze, TX.last and later logdata ARGS:birch_a. Baseline Rust
  accepts but substitutes ARGS:/^birch_/ for physical identity. Two unequal
  matching fields additionally retain the wrong value.
- Root cause: compile retains physical selector candidates correctly, but three
  evaluator context-policy gates recognize only ARGS_GET after target append:
  physical name projection, original-pattern effect grouping and final retained
  context. The standalone combined-pattern gate stops applying after append.
  msg_physical_identity_indices describes appended ByMsg provenance; changing
  that compile metadata alone cannot fix original-pattern contexts or values.
- Fix: reuse query-pattern policies for query-only ARGS, including appended
  pattern identity, while retaining original-prefix/appended-suffix effect order.
  No value-based origin recovery, hardcoded test identifiers or new dependencies.
- History: bounded residual left outside T2202's explicit ARGS_GET metadata fix;
  #1306 repaired candidate ordering, not these later context projections. Not
  established as a newly introduced #1306 regression.
- Evidence: shared T-2713 artifacts 4738bf9d-96d8-4bce-b31d-83f518932d2d,
  8406540a-ce36-45bf-88de-762b35e9020a; fresh public clients, exact inputs,
  reproduction script, native provenance and raw before/after in
  verification/combined-args-append/. No hidden data or native instrumentation.
- Permanent regression: target_update::combined_args_append (three selectable
  tests), normal/boundary/error, query ARGS/ARGS_GET/bare controls, two-field
  unequal values, callbacks/retention/plural data/TX readback/later consumer.
- Related open scope: T2724-BODY-PATTERN-CONTEXT-001, separately recorded.
- Independent verification: pending exact-head reviews; no closure claimed.
- Related bare-collection case: fresh ARGS-bare-1-literal/pattern controls
  exposed the same final retained-context omission (TX effects already agree).
  Fixed by the same query collection projection, with permanent paired controls.
