# T3429 target selector apostrophe acceptance

- **Category:** functional loading gap
- **Status:** fixed locally; permanent regression added
- **Related evidence:** PR #1621, original cases `action-ctl_rule_remove_target_by_id.json#11` and `action-ctl_rule_remove_target_by_tag.json#9`.
- **Observed difference:** ModSecurity v3.0.17 accepts and executes both rules, whose target is `ARGS:foo'bar`; Rust previously rejected the action list at the apostrophe.
- **Cause:** generic action-name tokenization excluded apostrophes even though ctl operands are opaque native scanner operands and the ctl target grammar admits apostrophes.
- **Fix:** give ctl entries a dedicated generic action-list token path; existing ctl semantic validation still validates controls and target selector alphabet. No fixture IDs or literal test strings are special-cased.
- **Regression:** `native_target_removal_rules_accept_quoted_apostrophe_targets` loads and executes both by-ID and by-tag controls through `Engine::load` and transaction APIs.
- **Validation:** `cargo test -p modsec --test phase1 native_target_removal_rules -- --nocapture` (see PR for current SHA and further checks).

The complete paired fixture inventory and observations remain in PR #1621 and its linked T-3409 evidence; this focused record does not replace that evidence or collapse the other 20 cases into this root cause.
