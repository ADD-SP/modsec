# Re-evaluating the logging phase

`Transaction::process_logging` finalizes phase 5 once; repeated calls remain
idempotent for compatibility. Hosts that deliberately need the observable
effects of another phase-five execution can call
`Transaction::re_evaluate_logging` after successful finalization. The explicit
call executes matching rules again against retained transaction inputs and
state, appending rule messages and repeating actions such as `TX` updates. It
does not reopen input attachment, recalculate audit eligibility, or dispatch a
sink. Finalized audit inspection and serializers are read-only observations.

The test `explicit_logging_re_evaluation_replays_phase_rules_without_reopening_finalization`
uses a local synthetic fruit-label rule with audit disabled, and checks the
matched-rule message and counter increments. Existing tests continue to check
that repeated `process_logging` remains idempotent and that a miss remains a
miss. This bounded API is not a claim of parity for every repeatable phase,
intervention, audit routing or delivery behavior. See
`verification/gaps/LOGGING-REENTRY-001.md` for scope and evidence status.

