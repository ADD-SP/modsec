# Rule engine mode

Engine::load follows ModSecurity 3.0.17's default: without SecRuleEngine, rules run in DetectionOnly. Matching rules, TX changes and messages remain observable, but disruptive actions do not intervene. Explicit On enables blocking; Off skips evaluation. The final repeated directive determines the effective mode.

Transaction::rule_engine_mode() reports the effective mode. The separate read-only Transaction::rule_engine_mode_setting() reports startup provenance: Explicit(DetectionOnly) when specified, PropertyNotSet when omitted. Omission still has the effective DetectionOnly fallback; it is not Enabled. This getter does not describe an engine override or explain why the fallback was selected.

The host_readback_reports_transaction_owned_startup_mode_across_phases regression uses the shared benign synthetic fruit rule with matching and nonmatching labels. It compares explicit DetectionOnly with an otherwise identical omitted-setting control across interleaved transactions, reads provenance before and after phases 1 and 2, and checks transaction-local messages. Paired public native v3.0.17 observations and limits are in verification/gaps/ENGINE-MODE-READBACK-001.md.
