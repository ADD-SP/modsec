# T1757 — `SecAction` inherits phase-default log choice

- Category: semantic difference
- Status: fixed in PR #893; independent verification pending
- Scope: ordinary, non-chain `SecAction` declaration-time log choice only
- Found on: `0a4edc479a111fee9bc0b127197811b139048082` (residual #2 in public comment #7767166715)
- Expected: if a phase has `SecDefaultAction ... nolog`, a `SecAction` in that phase without its own `log`/`nolog` retains its message without delivering a primary message callback. An explicit declaration `log` or `nolog` overrides the default. This does not suppress rule execution, updates, TX effects, or later readers.
- Before: Rust retained and delivered messages for IDs 917419 (`kumquat`) and 917422 (`medlar`) where native retained and delivered none for the nolog-default case.
- Fix: `crates/modsec/src/compile.rs` selects the phase default log bit only when no explicit log control was declared. It does not inherit executable default actions or alter callbacks/retention.
- Regression: `cargo test -p modsec --test rule_messages --locked`; `secaction_inherits_phase_default_log_unless_explicitly_overridden` covers nolog inheritance, explicit log/nolog, phase isolation, hit/miss and the no-update `SecRule` contrast. The existing `secaction_log_and_nolog_follow_last_action_in_source_order` covers ordered controls.
- Designer's native evidence (not independent verification): artifact `b4b5e511-0db7-49af-a2ab-201967873b44`, SHA-256 `c0d1d485bb3d2061fbd1da01963aef6b181127ebaaf9172d9b5d41e886a260ff`; 593 local synthetic configs, including explicit overrides, repeated update controls before/after declarations, phase behavior, omitted/empty labels, duplicate defaults, fresh transactions and TX reads. Public reduction reproduced first. Source/commands/raw outcomes and limitations are in the artifact.
- Limitations: paired Rust after-fix measurements, broader permanent error/edge regressions, and independent confirmation remain pending. No missing-variable behavior, external sinks or security scenarios were tested. No indirect §6.4 object affected; this is not a safety clearance.
- Fix version and independent result: PR #893, `d971fdb02a2b63257952ac0d67800425641a7395`; pending.
