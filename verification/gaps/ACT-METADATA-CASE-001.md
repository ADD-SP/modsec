# ACT-METADATA-CASE-001

- Category: compatibility discrepancy; status: fixed, pending independent native recheck.
- Scope: ASCII case variants of `rev`, `accuracy`, and `maturity` action names in ordinary `SecRule` and `SecAction` action lists. This does not broaden case handling of unrelated actions or alter existing duplicate/first-metadata projection semantics.
- Evidence at discovery: local v3.0.17 scanner source `/opt/modsecurity-3.0.17/src/parser/seclang-scanner.ll` defines `ACTION_REV`, `ACTION_ACCURACY`, and `ACTION_MATURITY` using Flex `(?i:...)` case-insensitive patterns. Rust lowering had case-sensitive equality checks for these names in both rule paths.
- Expected: uppercase and mixed-case spellings are recognized and their existing values appear in the ordinary in-memory `RuleMessage` metadata; unrelated unknown action names remain load errors.
- Regression: `crates/modsec/tests/rule_messages.rs` test `descriptive_metadata_names_accept_ascii_case_variants_on_rules_and_actions`, plus `unknown_metadata_action_still_fails_loading`.
- Fix: case-insensitive ASCII comparisons in existing action lowering only. No sinks or external side effects.
- Verification: `cargo test --locked --workspace`; `cargo clippy --locked --workspace --all-targets -- -D warnings`; `cargo +nightly fmt --all -- --check` (all passed before addition of the isolated unknown-action test; rerun before publication).
- Limitation: scanner-source evidence, not a direct native public-loader transaction comparison; native runtime recheck remains outstanding.
