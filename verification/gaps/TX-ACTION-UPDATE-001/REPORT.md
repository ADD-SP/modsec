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

## T-2915 adjacent disruptive/default composition (open)

Author characterization on public main `e004aee19701ef9de863d23c588474fc4e8ffa43` exposes an additional unsupported composition. Exact fixture and public clients: `../CONDITIONAL-DEFAULT-TX-ORDER-001/update.conf`, `native.cpp`, `rust.rs`; commands/environment in that directory's README. Both accept. Declared matching conditional rule assigns fruit=apple and denies 428, phase default copies fruit into copy, update sets fruit=plum. Pristine native v3.0.17 executes declared assignment, default copy=apple, then update fruit=plum and **does not intervene**. Baseline Rust intervenes 428, fruit=apple, copy absent. After the separate T-2915 default-order repair, Rust still intervenes 428, fruit=apple, but copy=apple. Raw before/after results retained there, each POST/GET/POST on fresh transactions. Native `executeActionsAfterFullMatch` runs post-match updates after defaults and marks `disruptiveAlreadyExecuted`, suppressing declared disruption even for a setvar-only update; Rust appends updated assignments after declared disruption. This composition remains **open and not repaired by T-2915**. It is not merged into the default-assignment root cause and no existing assertion is weakened.

中文：T-2915 发现另一开放组合差异：带 deny 的普通条件规则声明 fruit=apple，默认复制到 copy，更新再设 fruit=plum。原生先声明赋值、再默认复制、再更新，且不干预；Rust 修复默认顺序后仍干预 428，跳过更新。原始输入、两端前后结果和命令在上述关联目录。此问题与默认赋值提前返回分开，T-2915 不修复，未削弱原有断言。
