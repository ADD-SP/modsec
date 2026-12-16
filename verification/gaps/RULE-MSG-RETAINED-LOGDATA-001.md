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
- Participant paired measurements: source and raw evidence are preserved in artifact `921fc749-96e8-4274-b656-16dcaefa6b8b` (SHA-256 `4b8754a351786de875bade8269c62928f4dec50f8df2a8c436cbc67c1c0aec2d`); it contains paired public clients, 19 identical physical fixtures, exact commands/environment, raw outputs and bilingual report. On BEFORE `b77a77e84b5f3adcb8bb92b04588c004d7c7e82e` and initial AFTER `8369e7f3bb70c281f19bee266106cec985d7f045`, native returned empty retained `RULE:msg`; Rust BEFORE errored and the initial AFTER incorrectly expanded it as `longan`. Controls measured empty retained `RULE:msg` for literal, present/absent TX templates and prior-message inputs; assignment RHS still copies the effective message. Known `RULE:rev` is empty in retained data, while `REQUEST_METHOD` expands. Typed unknown controls remain distinct (unknown `RULE` is typed `InvalidMacro`; unknown request selector shows separate load/runtime differences). The follow-up fix at `554e7465` now projects `RULE:msg` empty only in retained logdata context, preserving assignment behavior. A current-code participant rerun at `7f2a8629ef6f39d35b029b8905914f0137b96acd` reports agreement with native on 17 known-macro fixtures, including the exact case and listed controls; this supplement, its raw outputs, clients, scripts, fixtures, locks, normalized results, and environment are preserved under `verification/gaps/RULE-MSG-RETAINED-LOGDATA-001/evidence-7f2a862/`. It is not independent verification and does not cover unknown-selector parity (two typed-error controls remain different), full engine suites, logging sinks, chain/response behavior, or the separately scoped assignment/plural/event-selection tasks. The current code head contains no code change after this measured revision; the follow-up HEAD only updates the bilingual ledger and stores evidence. Independent paired verification remains pending.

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
- 参与者配对测量：源码和原始证据保存在附件 `921fc749-96e8-4274-b656-16dcaefa6b8b`（SHA-256 `4b8754a351786de875bade8269c62928f4dec50f8df2a8c436cbc67c1c0aec2d`），包括成对公开客户端、19 个相同物理夹具、确切命令/环境、原始输出及双语报告。在 BEFORE `b77a77e84b5f3adcb8bb92b04588c004d7c7e82e` 与初始 AFTER `8369e7f3bb70c281f19bee266106cec985d7f045`，native 保留的 `RULE:msg` 为空；Rust BEFORE 报错，初始 AFTER 错误地展开为 `longan`。测得字面值、TX 模板存在/缺失及先前消息控制中的保留 `RULE:msg` 均为空；assignment RHS 仍复制有效消息。已知 `RULE:rev` 在保留数据中也为空，而 `REQUEST_METHOD` 会展开。类型化未知控制有区别（未知 `RULE` 为类型化 `InvalidMacro`；未知请求选择器另有加载/运行差异）。后续修复 `554e7465` 仅在保留 logdata 上下文投影为空，保持 assignment 行为。当前代码参与者在 `7f2a8629ef6f39d35b029b8905914f0137b96acd` 的重跑报告称，17 个已知宏夹具与 native 一致，包括原例及上述控件；补充报告、原始输出、客户端、脚本、夹具、锁文件、规范化结果和环境保存在 `verification/gaps/RULE-MSG-RETAINED-LOGDATA-001/evidence-7f2a862/`。这不是独立验证，且不覆盖未知选择器一致性（两个强类型错误控件仍有差异）、完整引擎测试、日志落盘、链/响应行为，或独立范围的 assignment/plural/event-selection 任务。当前代码 head 在此测量版本后无代码变更；后续提交仅更新双语 ledger 并保存证据。独立配对验证仍待完成。
