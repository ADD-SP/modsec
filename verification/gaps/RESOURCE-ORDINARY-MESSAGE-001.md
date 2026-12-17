# RESOURCE label expansion in ordinary rule messages / 普通规则消息中的 RESOURCE 标签展开

## English

- **Category/status:** semantic difference; repaired on PR #1073, pending merge and integrated independent follow-up.
- **Scope:** named `RESOURCE.label` expansion in ordinary retained `msg` and `logdata`, when the rule has explicitly selected a RESOURCE key. An absent selection remains distinct from a selected empty key. No changes to RESOURCE assignment, host binding, or unrelated macro families.
- **Discovery/evidence:** public issue #1052, comment #7798466954, reports native v3.0.17 expands the selected label while Rust returned `InvalidMacro` and subsequent phase failures. The exact original fixture was unavailable. `verification/evidence/T-2215/PUBLIC-7798466954.md` records the public report; `REPORT.md` identifies the synthetic reconstruction as such.
- **Reproduction:** frozen ordinary synthetic fruit fixtures, inputs, public-client raw observations, normalized observations, comparison and version/build records are in `verification/evidence/T-2215/`. See `REPORT.md` for exact checkpoint, commands, comparison endpoints, limitations and continuity. Designer agent-5239's AFTER at `3a4f0fc9e66bf7837dad64aa5d5caf4658e92131` is participating-author evidence, not independent verification. The installed native data was not rerun AFTER. The paired report found 10/12 configurations (30/36 transactions) equal; differences in empty-operator and empty-key `setrsc` boundary cases remain explicit and are not claimed as fixed by this change.
- **Regression:** `crates/modsec/tests/readback.rs` exercises selected and absent/empty RESOURCE contexts for message and retained logdata.
- **Implementation:** both retained-message expansion paths thread the existing selected RESOURCE handle/key; lookup is limited to named members and skips lookup when the key is absent. Same-rule action/binding order and existing unknown/unrelated macro handling are retained.
- **Limitations:** exact historical fixture unavailable; synthetic reconstruction only. No broad compatibility or audit/error-log parity claim. Independent reviewer evidence is recorded in PR discussion. No project-authored unsafe/FFI objects changed.

## 中文

- **类别/状态：** 语义差异；PR #1073 已修复，等待合并及集成版本的独立后续验证。
- **范围：** 规则显式选择 RESOURCE 键时，在普通保留的 `msg` 和 `logdata` 中展开命名的 `RESOURCE.label`。未选择与显式选择空键保持区分。不修改 RESOURCE 赋值、宿主绑定或无关宏族。
- **发现/证据：** 公开问题 #1052、评论 #7798466954 报告：原生 v3.0.17 展开所选标签，而 Rust 返回 `InvalidMacro` 并导致后续阶段失败。原始精确夹具不可用。公开报告见 `verification/evidence/T-2215/PUBLIC-7798466954.md`；`REPORT.md` 明确标注合成重建并非原始输入。
- **复现：** 冻结的普通合成果实夹具、输入、公开 API 客户端原始观测、规范化观测、比较结果及版本/构建记录均在 `verification/evidence/T-2215/`。精确检查点、命令、比较端点、局限和文件连续性见 `REPORT.md`。设计成员 agent-5239 在 `3a4f0fc9e66bf7837dad64aa5d5caf4658e92131` 的 AFTER 结果属于参与实现者证据，不是独立验证；AFTER 未重跑已安装的原生数据。配对报告中 12 个配置（36 个事务）有 10 个配置（30 个事务）相符；空操作数和空键 `setrsc` 边界仍有明确差异，本改动不声称修复这些问题。
- **回归：** `crates/modsec/tests/readback.rs` 覆盖所选及未选择/空键的 RESOURCE 消息和保留 logdata 上下文。
- **实现：** 两处保留消息展开路径传递既有已选 RESOURCE 句柄/键；查找仅限命名成员，未选择键时跳过查找。保留同规则动作/绑定时序及既有未知/无关宏处理。
- **局限：** 原始历史夹具不可用，仅合成重建；不声称全面兼容或审计/错误日志等价。独立审查证据记录于 PR 讨论。未修改项目自有 unsafe/FFI 对象。
