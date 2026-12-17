# T-2013 — 回放中缺失转换预期的断言状态

- **类别/状态：** 验证记账/模式缺陷；已修复并添加限定范围的合成 KAT；等待独立审查。
- **发现于：** 集成版本 `6d098bdd1498e3591f38793a442737795377df62`（#975），公开发现见 #975 评论 `7783151347`。
- **范围：** `verification/unit-replay/replay_transformations.py` 的实际 `replay_entry` 记录进入 `verification/unit-inventory/project_outcomes.py` 转换投影时的处理。
- **发现：** 回放将缺失的预期输出编码为 `expected_output_state: not_asserted`，投影却只接受 `missing`。因此，即使实际测量有效且绑定到来源，producer assertion validity 仍被错误标为 false。
- **修复：** 投影将 `not_asserted` 识别为当前回放模式中缺失预期的表示，同时兼容旧的 `missing` 记录。内在预期可断言性仍为 false；producer 正确报告 `assertion: not_asserted` 时，其断言一致性单独为 true。有效实测字节及配对实际值比较独立于 pass/fail。无效预期和不一致的断言元数据仍明确保留；来源预期可断言时仍按 fail-closed 处理。
- **回归/KAT：** `test_authenticated_replay_entry_composes_with_report_and_missing_sibling` 使用惰性合成 lowercase 输入、明确受信任的内存来源字节、真实 `replay_entry` 和配对报告；验证类型化实际值、`not_asserted`、投影有效性以及缺失 native 时不可用。既有 KAT 覆盖无效/错误预期、实际值缺失和 producer 元数据不匹配。
- **单独前置条件：** 操作到来源的绑定仍然必需；本修复不扩大绑定。KAT 显式构造受信任来源，不读取夹具文件或执行 producer。
- **复现：** `python3 -m unittest verification.unit-inventory.test_paired_transforms verification.unit-inventory.test_paired_report -q`。
- **限制：** 仅内存合成用例。不涉及官方数据/场景、native 执行、引擎行为、兼容性/套件/阶段计分，也不声称普遍有效。
