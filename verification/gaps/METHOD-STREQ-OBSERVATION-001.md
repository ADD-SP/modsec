# METHOD-STREQ-OBSERVATION-001 — narrow host evaluation facts

- Category: functionality gap (scoped capability added; broader coverage remains open).
- Status: partially addressed; keep open for unsupported selector/operator paths.
- Scope: synchronous Rust observer facts for ordinary scalar `REQUEST_METHOD @streq` only.
- Found at: `6755d276efc18de8f91c2c499542cc76a876186f`.
- Observation: the existing general rule-result observer did not expose the real method input, transformed candidate, expanded operand, or raw/effective equality results. Native v3.0.17 debug output exposes such ordinary operator details in measured synthetic fixtures, while the engine's existing `RuleObservation` is only rule outcome/context.
- Change: `Observer::on_method_streq` reports borrowed actual bytes and results with transaction, phase, and rule attribution for the one supported evaluator path. It does not fabricate debug strings or change native debug output.
- Regression: unit test `method_streq_observation_reports_real_scalar_facts_and_excludes_others` checks true/false results, exact actual synthetic values and rule attribution, plus exclusion of a different selector. Existing phase-one and observer-context grouped regressions remain applicable.
- Limits: chains, multi-match, target updates, custom resolution, non-method selectors and non-`@streq` operators are unsupported by this event. No claim is made for error logs, audit output, native string equivalence, or general debug-level semantics.
- Reproduction: `cargo test --locked -p modsec method_streq_observation_reports_real_scalar_facts_and_excludes_others`.
- Independent native comparison: assigned Designer owns paired author-side comparison; this record does not substitute for that evidence.
