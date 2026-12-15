# ENGINE-MODE-READBACK-001: transaction rule-engine mode host readback

- Category: feature; status: regression added.
- Scope: public Rust transaction API, startup effective rule-engine mode.
- Discovery: the transaction owned its effective `RuleEngineMode`, but the host had no public getter. Existing outcome/message markers could not directly distinguish or confirm the selected startup state.
- Expected: `Transaction::rule_engine_mode()` returns the current transaction-owned mode as `RuleEngineMode`, without mutation, before phase 1 and after phases 1 and 2. Explicit DetectionOnly and omitted-setting control values are compared; fresh transactions retain independent message state.
- Regression: `crates/modsec/tests/phase1.rs::host_readback_reports_transaction_owned_startup_mode_across_phases`.
- Reproduce: `cargo test -p modsec --test phase1 --locked host_readback_reports_transaction_owned_startup_mode_across_phases`.
- Boundary: tests synthetic fruit/method labels only. It does not test external traffic, security behavior, or attempts to disable rules. The omitted-setting default is DetectionOnly in this engine, so this pair intentionally reports equal mode values.
