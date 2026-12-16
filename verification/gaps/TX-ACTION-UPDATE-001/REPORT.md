# TX-ACTION-UPDATE-001: TX setvar actions supplied by action updates

- Category: semantic difference / capability increment
- Status: implemented; independent verification pending
- Discovered against: `167db8bbd0ac0ec1a0fbda3662d1c67ea95f7a7f`
- Scope: ordinary literal fruit `TX` assignment supplied by `SecRuleUpdateActionById` on non-chain rules only.
- Root cause: action updates were compiled only into metadata/transform overlays; the compiler discarded assignment entries instead of lowering them into runtime `RuleAction::SetVar` actions.
- Fix: compile these entries to the common setvar action and append them after declared actions, in update directive order.

## Retained native repro and outcomes

Participating designer artifact `cdb819cd-982f-419e-be28-c817b2ad3b89` (SHA-256 `c14d8013a175e9b44a301a4ce2fa361671dc4bfbc35faace236eefa781111b31`) contains unmodified-v3.0.17 C++ public-API client, all 15 synthetic configs, build/run commands and raw results. JSON fallback: `dae23cf8-44ca-4961-87f5-219082ac15d2`. Running `bash run.sh` from extracted `/tmp/t1866-native` reproduced the designer report; single fixture command: `./client fixtures/positive_after.conf`. Native loaded the fixture and executed three fresh transactions (GET, POST, GET).

Measured native results: update assignment takes effect after original assignment and before message/data expansion; later TX rules observe it; repeated updates are last-write-wins; update before or after target has the same effect; absent target and nonmatch have no effect; fresh transactions do not leak state. Quoted `apple`/`pear` literals accepted; empty RHS and bare `setvar` rejected. This run is a participating measurement, not independent verification.

## Rust paired regression and limits

`crates/modsec/tests/action_update.rs`: `updated_tx_assignment_runs_after_original_and_is_visible_later_only_on_match` and `repeated_tx_action_updates_are_ordered_and_invalid_operands_rejected`. They assert event message readback, later-rule visibility, update ordering, nonmatch/fresh transaction isolation, missing target no-op, and invalid operand rejection.

This does not implement assignment semantics for chain updates, non-TX collections, dynamic/macro values, action providers, phase overrides or target additions. Re-evaluate parser admission/quoting edge cases against v3.0.17 before broadening this deliberately bounded slice.
