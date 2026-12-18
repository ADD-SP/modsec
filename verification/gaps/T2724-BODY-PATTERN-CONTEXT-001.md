# T2724-BODY-PATTERN-CONTEXT-001

- Category/status: semantic difference, open follow-up, not repaired by T-2724.
- Observed revision: T-2724 query fix over bf61480a, integrated 4bff7b2d.
- Scope: ordinary positive phase-two form ARGS/ARGS_POST patterns with target
  append; combined ARGS noappend additionally fails selection.
- Evidence: verification/combined-args-append/after/*-2-*.form.* and inputs/
  configs; reproduce.sh sets FORM=1 on the public clients, sends POST /f,
  content type application/x-www-form-urlencoded, and the URI query as body.
  The request body access directive is enabled. No reference instrumentation.
- Minimal transaction: body birch_a=bronze, phase-two ARGS-2-literal.conf.
  Native callback/retained data ARGS:birch_a~bronze and TX.last ARGS:birch_a;
  Rust ARGS:/^birch_/~bronze and TX.last ARGS:/^birch_/. ARGS_POST likewise
  loses original physical identity with append, whereas its noappend control
  agrees for this matrix. Combined ARGS noappend produces no pattern message.
- Diagnosis: body selectors share the evaluator's physical-name fallback after
  standalone selector gates stop applying. Combined ARGS additionally disables
  the compiled single-pattern path outside query scope; fallback resolution
  does not select these body patterns. No claim that changing identity alone
  fixes body dictionary ordering, captures or action scheduling.
- Disposition: preserve separately rather than expand a measured query-only fix
  into unmeasured multi-source scheduling. Requires independent follow-up and
  permanent passing regression before closure. Task T-2724; PR pending.
- Additional limit: phase-two query-only combined ARGS patterns also differ
  (after/ARGS-2-*.{native,rust}.out), without FORM=1. Phase-one-only predicate
  projection is deliberate; this record preserves that later-phase residual.
