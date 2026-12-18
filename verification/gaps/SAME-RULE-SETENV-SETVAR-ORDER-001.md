# SAME-RULE-SETENV-SETVAR-ORDER-001: ordered setenv/setvar macro expansion

- **Category/status:** semantic difference; fixed in Rust by T-3299, independent paired verification remains open.
- **Scope:** one matched rule with `setenv` and `setvar` actions in a defined order, where the latter expands the same synthetic `ENV` label. No process environment access or external data is involved.
- **Provenance:** T-3258 / T-3267 investigation, carried into T-3299 on base `0f8b0c69a91bc44e215c2b8bf6cca96e69818f3c`; pre-fix observation was cold first transaction native 418 versus Rust 419, then second transaction 419 on both. See PR #1571 and its prior paired evidence.
- **Root cause:** request-header evaluation planned `setvar` effects in a separate pass from `setenv`, so macro expansion did not observe action-list ordering. ModSecurity applies same-rule effects in order: a preceding setenv is visible to a following setvar expansion. The implementation now walks the action list and applies these effects in sequence; it does not special-case rules or labels.
- **Regression:** `same_rule_setenv_and_setvar_expand_in_action_order_on_cold_and_warm_transactions` in `crates/modsec/tests/phase1/setenv_prototype.rs` asserts the cold and subsequent transaction behavior. The same test module covers reverse action order and an initialized host-provided synthetic value.
- **Reproduction boundary:** public Rust API, synthetic `PROTO_ORDER` label, no ambient environment, network, real secrets, or process-global mutation. Independent native re-run of the variants is pending.
