# Runtime retained-message declaration origin (T-2067)

**Category:** semantic difference. **Status:** implementation checkpointed; independent post-fix paired verification pending. **Scope:** runtime `RuleMessageContext.origin` for retained rule messages. Discovered on main `b6fd5e198b105d75fc18d0b9f2e39df6ba31be9c`, public PR #1005 report/comment 7791238434; original paired BEFORE evidence artifact `c21d4d9c-147c-4053-b924-d3d258b1a3c7`.

## Reproduction and observations

Use the public comment 7791238434 on PR #1005 for the full source clients, exact shared physical configurations, ordered transaction inputs, build/run commands and original raw comparison. The reference is the installed, unmodified ModSecurity 3.0.17; both implementations load the same fixture files and execute the same finite synthetic fruit-label cases. The report covers two live ruleset generations, four transactions each, 32 transactions and 92 retained messages per implementation. Static declaration joins were correct, but runtime message-context origins had 20 mismatches: duplicate-ID `grapefruit` and `nectarine`, chain starter `persimmon` followed by same-ID standalone `tangerine`, and anonymous actual ID 0 `gooseberry`. Original detailed report and complete BEFORE source-only archive are referenced in the PR discussion; the participating Designer's source-only prototype archive is preserved alongside this record as `prototype-source-only.tar.gz` (SHA-256 `76dd9aa1a9370fb1ce9ee63bc7655c2db1978c013c5ed3fc67ac35488fb76ff8`). That archive is prototype evidence, not independent verification.

## Root cause and repair

After load-time compilation, compiler-retained source lines remain positionally aligned with finalized executable rule groups, including chain collapse and removed entries. The transaction previously re-enriched every new message by numeric rule ID through the legacy lookup, which cannot identify an execution occurrence when IDs are duplicated and cannot resolve ID 0. The fix resolves each aligned physical origin once onto its immutable executable `Rule`; both retained-message emission paths copy the origin from the actual executing rule. No message/rule zip or inference from ID/text is used. Legacy ID lookup APIs remain unchanged; source-less compilation remains originless. The source attached to a chain is the executable starter's declaration. No unsafe code, dependency, logging transport, or audit activation changed.

Permanent regression: `crates/modsec/tests/rule_origin.rs::execution_occurrence::retained_origins_follow_executed_groups_not_ids_or_labels` tests repeated IDs and labels, successful and unsuccessful chain execution, conditional non-emission, anonymous actual ID 0, later phase, repeat transactions, two live generations, source-less input and invalid input. It passed at checkpoint `92d34511dd99e8f954d5e0aa4963cb35e08bd09f`; the focused target ran 17 tests.

The participating Designer reran the exact paired comparison on `92d34511dd99e8f954d5e0aa4963cb35e08bd09f` with freshly compiled source clients and the installed unmodified 3.0.17. Results: 32 transactions and 92 retained messages per side; all 20 origin mismatches resolved (8 grapefruit, 4 persimmon, 8 gooseberry), zero new observed; native observations unchanged and exactly 20 origin fields changed in the selected Rust observations. This is author-side corroborating evidence, not independent verification. Full source-only before/after bundle, fixtures, source clients, raw outputs, versions, commands, bilingual README and checksum manifest are preserved at `verification/evidence/t2067-occurrence-pair/`; archive SHA-256 `b64f8c88eedfb32f8e1481e5c0d7091530c6b33bb1d0920c2c82033ea508f62a`. Verify with `(cd verification/evidence/t2067-occurrence-pair/after-evidence && sha256sum -c MANIFEST.sha256)`. Reproduction: extract the bundle beneath that directory and run its `after-evidence/occurrence-after/rerun.sh` against a disposable product checkout at the stated checkpoint. The paired records cover the listed synthetic fruit fixtures only; they do not establish general compatibility.

## Check ledger (checkpoint `92d34511dd99e8f954d5e0aa4963cb35e08bd09f`)

- `cargo test -p modsec --test rule_origin --locked`: passed, 17 tests.
- `cargo test -p modsec --lib --locked`: passed, 277 tests.
- `cargo test -p modsec --test phase1 --locked three_independent_transactions`: passed, §2.1 regression (1; 97 filtered).
- `cargo test -p modsec --test enrolled_rules --locked`: passed, 4 tests.
- `cargo test -p modsec --test rule_messages --test custom_actions --test phase_observer_context --test action_update --locked`: passed (message/behavior regressions; included targets 92, 15, 1 and 48 tests respectively).
- `cargo test -p modsec --doc --locked`: passed, 60 doctests and 1 compile-fail test.
- `RUSTFLAGS='-D warnings' cargo build -p modsec --locked --lib`: passed.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed.
- `rustfmt +nightly --edition 2024 --config skip_children=true --check crates/modsec/src/compile.rs crates/modsec/src/evaluate.rs crates/modsec/src/lib.rs crates/modsec/tests/rule_origin.rs`: passed.
- `cargo +nightly fmt --all -- --check`: failed only on pre-existing, untouched formatting in `crates/modsec/tests/labels/tx_regex_numeric.rs:296`; participating Designer reproduced the same global-format failure on its unmodified baseline. No unrelated file was changed.
- `git diff --check`: passed.
- The paired source evidence was run by the participating Designer on the code checkpoint; not an independent check. Independent PR review and independent paired verification have been requested/are pending.

## 中文摘要

**类别：** 语义差异。**状态：** 已提交实现检查点，等待独立修复后对照。**范围：** 运行时保留规则消息的 `RuleMessageContext.origin`。问题见主线 SHA `b6fd5e198b105d75fc18d0b9f2e39df6ba31be9c`、PR #1005 评论 7791238434；修复前成对证据 artifact：`c21d4d9c-147c-4053-b924-d3d258b1a3c7`。

公开 PR 评论包含完整源程序、双方共用的物理规则文件、事务输入、命令和原始对照结果。使用未修改的 ModSecurity 3.0.17；两个实现读取相同文件并运行合成水果标签用例。两代同时存活的规则集、共 32 个事务、每端 92 条消息。静态声明关联正确，但运行时来源有 20 处差异，涉及重复 ID 的 `grapefruit`/`nectarine`、链起始规则 `persimmon` 与同 ID 独立动作 `tangerine`，以及实际 ID 为 0 的匿名规则 `gooseberry`。参与设计者在实现检查点上用新编译的客户端重跑后，20 处差异均消失，未观察到新增异常；这不是独立复验。完整的前后源代码、夹具、命令、原始输出、版本与校验清单位于 `verification/evidence/t2067-occurrence-pair/`，压缩包 SHA256 为 `b64f8c88eedfb32f8e1481e5c0d7091530c6b33bb1d0920c2c82033ea508f62a`。

根因是消息发出后按数字规则 ID 回查来源；重复 ID 和匿名 ID 无法唯一标识实际执行规则。修复在加载时将编译器保留的源行与最终可执行规则组对齐，并将来源绑定到不可变规则对象；两个消息发出点直接复制当前执行规则的来源。旧 ID 查询 API 保持不变，无来源输入仍无来源。永久测试覆盖链、重复 ID/标签、条件跳过、匿名 ID 0、后续阶段、重复事务、两代规则集、无来源输入和错误加载。检查点 `92d34511dd99e8f954d5e0aa4963cb35e08bd09f` 上定向目标 17 项、库 277 项、§2.1 回归 1 项及 enrollment 4 项均通过；附加相关行为 156 项、文档测试 60 项及 1 项编译失败测试通过。`-D warnings` 库构建与全目标 Clippy、变更文件 nightly rustfmt 检查、diff 检查均通过。全仓 nightly 格式检查仅因未修改文件 `tx_regex_numeric.rs:296` 的基线格式问题失败，参与设计者也在未修改基线上复现。独立审查/验证仍未完成。
