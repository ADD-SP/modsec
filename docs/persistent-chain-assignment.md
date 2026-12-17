# Persistent collection assignments in chains

## Scope and measured behavior

This note covers ordinary `GLOBAL`/`RESOURCE` assignments in a single phase-1
rule chain with one pre-bound synthetic collection key (`fruit`). It does not
cover expiry, initialization timing changes, sessions, credentials, or other
security behavior. The native comparison uses the locally supplied, unchanged
ModSecurity v3.0.17 and harmless fruit labels only. Paired raw results and the
reproduction source/command are indexed from `verification/gaps/`.

Assignments are dispatched at the member that matched. Thus a starter's
assignment is available when the child evaluates; an assignment on a matched
child remains visible even when a later chain link misses, and a subsequent
independent rule can observe it. A starter miss dispatches neither member's
assignment. A complete chain dispatches each matched member once. The same
member timing applies to ordinary TX assignments; TX remains transaction-local.
An independent fresh transaction can observe the GLOBAL values, whereas a
fresh TX transaction cannot inherit the prior TX values. `initcol` timing is
unchanged.

A matched GLOBAL delete is likewise applied at that chain member and remains
visible after a later link misses; the independent Rust regression verifies
the stored value is absent and a later retained pass/log marker still runs.

Permanent focused coverage is in `collection_state::global_regressions::global_keyed_reader` and `chained_rules` (the shared integration targets at `crates/modsec/tests/collection_state.rs` and `crates/modsec/tests/chained_rules.rs`). Select each regression individually with `cargo test --locked -p modsec --test collection_state global_regressions::global_keyed_reader::global_chain_assignments_follow_each_matching_member_without_duplicate_dispatch -- --exact`, `cargo test --locked -p modsec --test collection_state global_regressions::global_keyed_reader::global_setvar_in_chain_is_visible_to_child_only_after_starter_matches -- --exact`, and `cargo test --locked -p modsec --test chained_rules tx_chain_child_assignment_is_visible_after_a_later_link_misses -- --exact`. The tests are named `global_chain_assignments_follow_each_matching_member_without_duplicate_dispatch`,
`global_setvar_in_chain_is_visible_to_child_only_after_starter_matches`, and
`tx_chain_child_assignment_is_visible_after_a_later_link_misses`. Assertions
use retained pass/log markers rather than deny/status behavior.
The paired scope, reproduction commands and native raw evidence are recorded in
[`verification/gaps/T1208-GLOBAL-CHAIN-ASSIGNMENT.md`](../verification/gaps/T1208-GLOBAL-CHAIN-ASSIGNMENT.md).

## 持久集合赋值与规则链

### 范围与实测行为

本文仅覆盖单阶段规则链中、预先绑定到合成键 `fruit` 的普通
`GLOBAL`/`RESOURCE` 赋值。不涉及过期行为、初始化时机变更、会话、凭据或
其他安全行为。原生对照使用本地提供且未修改的 ModSecurity v3.0.17，输入
仅含无害的水果标签。成对原始结果、复现源码和命令见
`verification/gaps/` 索引。

赋值在对应规则链成员匹配时执行。因此，起始规则的赋值可供子规则读取；
子规则已匹配后，即使后续链环节未匹配，其赋值仍可见，之后的独立规则也
可读取该值。起始规则未匹配时，不执行任何链成员赋值。完整链中每个匹配
成员只执行一次。普通 TX 赋值遵循相同的成员时机，但 TX 仍为事务局部状态。
独立的新事务可读取 GLOBAL 值，而新的 TX 事务不会继承先前事务的 TX 值。
`initcol` 的时机保持不变。

匹配成员上的 GLOBAL 删除同样在该成员处生效，即使后续链环节未匹配也保持
可见；独立 Rust 回归测试验证集合值已删除，且之后的 pass/log 标记仍会执行。

永久聚焦测试分别位于共享集成目标 `crates/modsec/tests/collection_state.rs`（模块 `global_regressions::global_keyed_reader`）和 `crates/modsec/tests/chained_rules.rs`。可逐项运行：`cargo test --locked -p modsec --test collection_state global_regressions::global_keyed_reader::global_chain_assignments_follow_each_matching_member_without_duplicate_dispatch -- --exact`、`cargo test --locked -p modsec --test collection_state global_regressions::global_keyed_reader::global_setvar_in_chain_is_visible_to_child_only_after_starter_matches -- --exact`、`cargo test --locked -p modsec --test chained_rules tx_chain_child_assignment_is_visible_after_a_later_link_misses -- --exact`。测试名称分别为
`global_chain_assignments_follow_each_matching_member_without_duplicate_dispatch`、
`global_setvar_in_chain_is_visible_to_child_only_after_starter_matches` 和
`tx_chain_child_assignment_is_visible_after_a_later_link_misses`。断言使用保留的
pass/log 标记，不使用 deny/status 行为。
