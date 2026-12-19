# ACTION-TX-POINT-ORDER-001

- Category: semantic regression.
- Status: targeted Rust regression passes after scheduling correction; independent native comparison/review remains outstanding.
- Scope: registered custom `Action` calling `ActionContext::tx_value` interleaved with ordinary TX `setvar` actions in one matched rule.
- Discovery: task T-3327, merged baseline `1f1d4af55503ce81a892cabd89697ec444f701a5`; existing regression `action_api::view::action_reads_effective_tx_value_at_its_point_in_action_order` failed with `true:6` instead of `true:2`. Public report #1580 / evidence 7856320875 identifies the regression.
- Root cause: commit `f9194505e` partitions every scheduled action into a SetVar-first pass, moving a later `setvar:tx.fruit='pear'` ahead of a custom action in the source action list. That makes the context read future TX state.
- Fix: preserve scheduled source order for actions other than `SetEnv`; defer `SetEnv` only, retaining the established setvar-before-setenv macro-expansion behavior while custom actions and setvar retain their relative order.
- Regression: existing permanent test in `crates/modsec/tests/action_api/view.rs`; retains its point-in-order read (`true:2`) and final late-setvar value (`'pear'`). No test assertions were changed.
- Checks on working revision based on `1f1d4af55503ce81a892cabd89697ec444f701a5`: targeted test before fix reproduced failure (`true:6`); after fix targeted test passed (1 passed); `cargo test --locked -p modsec --test phase1 setenv_prototype` passed (12 passed), including same-rule setvar-before-setenv cold/warm and action-order cases. Offline Rust-only checks; no native comparator run or general parity claim.
- §6.4 impact: safe Rust only; no unsafe/FFI/dependency scope change.
