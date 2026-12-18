# `setenv` in multi-match rules

For the supported ordinary multi-match candidate replay path, `setenv` is now evaluated at each successful candidate round, in the same action slot as other per-round assignments. A rule with no successful candidate does not schedule the action. Existing chain completion still gates chain-member actions. The transaction-local environment overlay is available to subsequent rule evaluation and macro expansion; it does not mutate the host process environment.

This is deliberately not native process-environment behavior. The native `setenv` action updates process state and may be visible outside the transaction (with platform/process concurrency implications). This engine confines changes to the transaction's protected local overlay, isolates transactions, and makes no claim of process-global visibility or native cross-transaction semantics. Other selector families, action error/partial-state details, and every chain/multi-match combination remain bounded by their implementation and tests; no blanket parity claim is made.

The regression is in `chained_rules::multi_match::multimatch_setenv_runs_for_each_successful_round_and_later_reads_local_overlay`; run with `cargo test --locked -p modsec --test chained_rules multi_match::`.
