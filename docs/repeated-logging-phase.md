# Re-evaluating the logging phase

`Transaction::process_logging` finalizes phase 5 once; repeated calls remain
idempotent for compatibility. Hosts that deliberately need the observable
effects of another phase-five execution can call
`Transaction::re_evaluate_logging` after successful finalization. The explicit
call executes matching rules again against retained transaction inputs and
state, appending rule messages and repeating actions such as `TX` updates. It
does not reopen input attachment. After a successful opt-in reevaluation, the
host-facing audit selection is refreshed from accumulated transaction facts;
this can make a RelevantOnly record newly available. It does not dispatch a
sink. Repeating `process_logging` alone remains idempotent. Finalized audit
inspection and serializers are read-only observations.

The test `explicit_logging_re_evaluation_replays_phase_rules_without_reopening_finalization`
uses local synthetic fruit-label rules with audit disabled and RelevantOnly,
checking matched-rule messages, counter increments, and late audit-view
availability. Existing tests continue to check
that repeated `process_logging` remains idempotent and that a miss remains a
miss. This bounded API is not a claim of parity for every repeatable phase,
intervention, audit routing or delivery behavior. See
`verification/gaps/LOGGING-REENTRY-001.md` for scope and evidence status.

