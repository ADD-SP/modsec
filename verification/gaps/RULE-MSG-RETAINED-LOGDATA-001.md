# RULE-MSG-RETAINED-LOGDATA-001

- Category: semantic difference
- Status: fixed; independent verification pending
- Scope: current declaration-time `RULE:msg` projected inside retained ordinary rule logdata
- Discovery: T-1645, engine #845 public #7761643626, supplied reproducer on `81cbf7b0451a09456845f4fcbbb37234bbe7f1c0`
- Input: `SecRule REQUEST_METHOD "@streq PATCH" "id:975930,phase:1,pass,log,msg:'longan',logdata:'self=%{RULE:msg}'"`
- Expected: matching PATCH retains `self=longan`; GET retains no event; a fresh matching transaction independently retains the same value.
- Observed before fix: public native v3.0.17 retained `self=longan`; Rust produced `InvalidMacro` for `RULE:msg` and no event.
- Root cause: retained logdata expansion did not receive current rule declaration message metadata.
- Fix: pass the declaration message to retained-logdata projection and expand it with ordinary message semantics; this does not alter assignment expansion, event metadata selection, or unknown-macro policy.
- Regression: `crates/modsec/tests/current_rule_dynamic_logdata.rs`, `retained_logdata_can_reference_the_declared_current_rule_message`.
- Verification: `cargo test --locked -p modsec --test current_rule_dynamic_logdata` (3 passed).
- Limitations: literal, absent-message, template, and typed-invalid-macro controls have not yet been independently paired against native for this entry.

## 中文

- 类别：语义差异
- 状态：已修复；等待独立验证
- 范围：普通规则保留的 logdata 中当前声明消息 `RULE:msg` 的投影
- 发现：T-1645，engine #845 public #7761643626，复现输入见上；基线 `81cbf7b0451a09456845f4fcbbb37234bbe7f1c0`
- 预期：匹配的 PATCH 事务保留 `self=longan`；GET 无事件；新的匹配事务独立得到相同值。
- 修复前观测：未修改的 v3.0.17 公共 native 接口保留 `self=longan`；Rust 对 `RULE:msg` 返回 `InvalidMacro` 且无事件。
- 根因：保留 logdata 的展开流程未收到当前规则声明消息元数据。
- 修复：将声明消息传入保留 logdata 投影，并按普通消息语义展开；不改变赋值展开、事件元数据选择或未知宏策略。
- 回归：`crates/modsec/tests/current_rule_dynamic_logdata.rs` 中 `retained_logdata_can_reference_the_declared_current_rule_message`。
- 验证：`cargo test --locked -p modsec --test current_rule_dynamic_logdata`（3 项通过）。
- 局限：本条尚未对 literal、无消息、模板及类型无效宏控制进行独立 native 配对。
