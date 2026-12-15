# RULE-MSG-001 — ordinary current-rule message selector

- Category: functionality gap
- Status: fixed in this PR; independent verification pending
- Scope: ordinary rule `RULE:msg` selector with literal `msg` action values
- Found on: `a2ee84ab5465a457ba09c9e080adc2a68528be31`
- Expected: v3.0.17 accepts and evaluates `RULE:msg` for the rule currently being evaluated; absent message has no candidate, and values are not retained from a prior rule.
- Observed before fix: compilation rejected `RULE:msg` as an unsupported variable.
- Evidence: `/opt/modsecurity-3.0.17/test/test-cases/regression/variable-RULE.json`, cases RULE (5/7), (6/7), and (7/7); v3.0.17 expectations include target value `message123` for `RULE:msg` on the same rule.
- Reproduction: `cargo test --locked -p modsec --test rule_msg`
- Regression coverage: `crates/modsec/tests/rule_msg.rs` covers current-rule matching, absent member, no prior-rule leakage, and case-insensitive selector spelling.
- Limitations: macro projection, chained rules, and other `RULE` members are not implemented by this change.
- Fix version and independent result: pending publication/review.
