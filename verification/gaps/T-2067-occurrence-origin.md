# Runtime retained-message declaration origin (T-2067)

**Category:** semantic difference. **Status:** implementation checkpointed; independent post-fix paired verification pending. **Scope:** runtime `RuleMessageContext.origin` for retained rule messages. Discovered on main `b6fd5e198b105d75fc18d0b9f2e39df6ba31be9c`, public PR #1005 report/comment 7791238434; original paired BEFORE evidence artifact `c21d4d9c-147c-4053-b924-d3d258b1a3c7`.

## Reproduction and observations

Use the public comment 7791238434 on PR #1005 for the full source clients, exact shared physical configurations, ordered transaction inputs, build/run commands and original raw comparison. The reference is the installed, unmodified ModSecurity 3.0.17; both implementations load the same fixture files and execute the same finite synthetic fruit-label cases. The report covers two live ruleset generations, four transactions each, 32 transactions and 92 retained messages per implementation. Static declaration joins were correct, but runtime message-context origins had 20 mismatches: duplicate-ID `grapefruit` and `nectarine`, chain starter `persimmon` followed by same-ID standalone `tangerine`, and anonymous actual ID 0 `gooseberry`. Original detailed report and complete BEFORE source-only archive are referenced in the PR discussion; the participating Designer's source-only prototype archive is preserved alongside this record as `prototype-source-only.tar.gz` (SHA-256 `76dd9aa1a9370fb1ce9ee63bc7655c2db1978c013c5ed3fc67ac35488fb76ff8`). That archive is prototype evidence, not independent verification.

## Root cause and repair

After load-time compilation, compiler-retained source lines remain positionally aligned with finalized executable rule groups, including chain collapse and removed entries. The transaction previously re-enriched every new message by numeric rule ID through the legacy lookup, which cannot identify an execution occurrence when IDs are duplicated and cannot resolve ID 0. The fix resolves each aligned physical origin once onto its immutable executable `Rule`; both retained-message emission paths copy the origin from the actual executing rule. No message/rule zip or inference from ID/text is used. Legacy ID lookup APIs remain unchanged; source-less compilation remains originless. The source attached to a chain is the executable starter's declaration. No unsafe code, dependency, logging transport, or audit activation changed.

Permanent regression: `crates/modsec/tests/rule_origin.rs::execution_occurrence::retained_origins_follow_executed_groups_not_ids_or_labels` tests repeated IDs and labels, successful and unsuccessful chain execution, conditional non-emission, anonymous actual ID 0, later phase, repeat transactions, two live generations, source-less input and invalid input. It passed at checkpoint `92d34511dd99e8f954d5e0aa4963cb35e08bd09f`; the focused target ran 17 tests. Before-fix failure and prototype AFTER paired outputs are in the preserved Designer source archive; an independent AFTER paired run is pending.

## Check ledger (checkpoint `92d34511dd99e8f954d5e0aa4963cb35e08bd09f`)

- `cargo test -p modsec --test rule_origin --locked`: passed, 17 tests.
- `cargo test -p modsec --lib --locked`: passed, 277 tests.
- `cargo test -p modsec --test phase1 --locked three_independent_transactions`: passed, §2.1 regression (1; 97 filtered).
- `cargo test -p modsec --test enrolled_rules --locked`: passed, 4 tests.
- No build, Clippy, or formatting result is claimed here yet for this checkpoint. See subsequent PR updates for those independent check outcomes and independent paired verification.

## 中文摘要

**类别：** 语义差异。**状态：** 已提交实现检查点，等待独立修复后对照。**范围：** 运行时保留规则消息的 `RuleMessageContext.origin`。问题见主线 SHA `b6fd5e198b105d75fc18d0b9f2e39df6ba31be9c`、PR #1005 评论 7791238434；修复前成对证据 artifact：`c21d4d9c-147c-4053-b924-d3d258b1a3c7`。

公开 PR 评论包含完整源程序、双方共用的物理规则文件、事务输入、命令和原始对照结果。使用未修改的 ModSecurity 3.0.17；两个实现读取相同文件并运行合成水果标签用例。两代同时存活的规则集、共 32 个事务、每端 92 条消息。静态声明关联正确，但运行时来源有 20 处差异，涉及重复 ID 的 `grapefruit`/`nectarine`、链起始规则 `persimmon` 与同 ID 独立动作 `tangerine`，以及实际 ID 为 0 的匿名规则 `gooseberry`。完整修复后独立对照尚待完成。随附原型源代码档案仅为参与设计方证据，不是独立复验。

根因是消息发出后按数字规则 ID 回查来源；重复 ID 和匿名 ID 无法唯一标识实际执行规则。修复在加载时将编译器保留的源行与最终可执行规则组对齐，并将来源绑定到不可变规则对象；两个消息发出点直接复制当前执行规则的来源。旧 ID 查询 API 保持不变，无来源输入仍无来源。永久测试覆盖链、重复 ID/标签、条件跳过、匿名 ID 0、后续阶段、重复事务、两代规则集、无来源输入和错误加载。检查点 `92d34511dd99e8f954d5e0aa4963cb35e08bd09f` 上定向目标 17 项、库 277 项、§2.1 回归 1 项及 enrollment 4 项均通过。
