# RULE-LOGDATA-CURRENT-DYNAMIC-001

- Category: semantic difference
- Status: implemented; independent verification pending
- Scope: current RULE:logdata selection for ordinary rules and ordinary children of completed chains, parent-inherited logdata
- Discovery: task T-1065; native v3.0.17 measurements in artifact 2c3723a1-ca58-468c-81f0-8a1013f58300; Rust baseline 99c42617341f6275dd4d71bd41360cf8a4bda9e8
- Evidence: artifact README lists commands, fixtures, environment and limits. Unmodified installed v3.0.17 public API shows RULE:logdata compares against expanded TX.fruit (dynamic apple/apple and apricot/apricot match; cross-fruit negatives do not). Parent-only dynamic logdata is selected by a chain child (positive match, negative does not). Literal controls, adjacent rules, absent field, missing-TX empty expansion, and explicit-empty rejection were also measured. Raw outcomes and environment are in the artifact.
- Root cause: current RULE:logdata projection exposed configured template bytes without runtime expansion.
- Fix: expand through existing runtime message path during projection; do not change retained-message formatting or chain ownership.
- Regression: crates/modsec/tests/current_rule_dynamic_logdata.rs, paired with the archived native fixtures. Existing empty_operator_metadata protects explicit empty rejection.
- Independent review pending.
- Limits: no claim for explicit child metadata, RULE:severity changes, action overrides, unrelated count behavior, or other phases/contexts.
