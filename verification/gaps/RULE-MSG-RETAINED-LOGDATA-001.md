# RULE-MSG-RETAINED-LOGDATA-001

- Category: semantic difference
- Status: fixed; independent verification pending
- Scope: current declaration-time `RULE:msg` projected inside retained ordinary rule logdata
- Discovery: T-1645, engine #845 public #7761643626, supplied reproducer on `81cbf7b0451a09456845f4fcbbb37234bbe7f1c0`
- Input: `SecRule REQUEST_METHOD "@streq PATCH" "id:975930,phase:1,pass,log,msg:'longan',logdata:'self=%{RULE:msg}'"`
- Expected: matching PATCH retains `self=` (empty RULE:msg projection); GET retains no event; a fresh matching transaction independently retains the same value.
- Observed before fix: a participant reports public native v3.0.17 retained event `975930|longan|self=` on PATCH, the same on fresh PATCH, and no event on GET. The original Rust observation was `InvalidMacro` for `RULE:msg` and no event. Native paired raw output is pending.
- Root cause: retained-logdata projection treated this recognized context-specific RULE selector as an error, suppressing the event.
- Fix: recognize `RULE:msg` in retained-logdata projection and emit an empty value, matching the participant-reported native behavior. No global empty fallback is added; this does not alter assignment expansion, event metadata selection, or unknown-macro policy.
- Regression: `crates/modsec/tests/current_rule_dynamic_logdata.rs`, `retained_logdata_can_reference_the_declared_current_rule_message`.
- Verification: `cargo test --locked -p modsec --test current_rule_dynamic_logdata` (3 passed).
- Limitations: literal, absent-message, template, and typed-invalid-macro controls have not yet been independently paired against native for this entry.

## 中文

- 类别：语义差异
- 状态：修复待验证；native 配对证据待补
- 范围：普通规则保留的 logdata 中当前声明消息 `RULE:msg` 的投影
- 发现：T-1645，engine #845 public #7761643626，复现输入见上；基线 `81cbf7b0451a09456845f4fcbbb37234bbe7f1c0`
- 预期：匹配的 PATCH 事务保留 `self=`（`RULE:msg` 投影为空）；GET 无事件；新的匹配事务独立得到相同结果。
- 修复前观测：参与者报告 native PATCH 事件为 `975930|longan|self=`，新 PATCH 相同，GET 无事件；Rust 此前对 `RULE:msg` 返回 `InvalidMacro` 且无事件。native 配对原始输出待补。
- 根因：保留 logdata 投影将此已识别的上下文相关 RULE 选择器当成错误，导致事件被抑制。
- 修复：在保留 logdata 投影中识别 `RULE:msg` 并产生空值；不改变赋值展开、事件元数据选择或未知宏策略。
- 回归：`crates/modsec/tests/current_rule_dynamic_logdata.rs` 中 `retained_logdata_treats_rule_message_as_empty_in_projection_context`。
- 验证：`cargo test --locked -p modsec --test current_rule_dynamic_logdata`（3 项通过）。
- 局限：本条尚未对 literal、无消息、模板及类型无效宏控制进行独立 native 配对。
