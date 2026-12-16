# RULE-LOGDATA-SETVAR-TX-001

- 类别：语义差异（普通非链式 SecRule 赋值）
- 状态：已实现；待独立验证
- 发现：T-1763，源自公开残余 #864 评论 7767166715 与 #881 评论 7767467273；基线 `34b879e6d38ce3f68801d3778745a813649f2319`
- 范围：声明期 `logdata` 经 `setvar:TX.copy=%{RULE:logdata}` 或小写点号别名消费的普通 SecRule。该路径中，声明 logdata 内缺失的 TX 宏扩展为空，TX 目标仍存在但为空。不会修改通用缺失变量规则或动作顺序。
- 根因：普通赋值展开对规范冒号拼写使用严格 RHS 宏处理，而实测原生消息模板路径（点号别名）对缺失 TX 宏按空值插值。
- 修复：仅当调用方为普通规则时，两个小写别名都使用现有缺失 TX 为空的消息插值；SecAction 与其他上下文保持原路径。
- 回归：`crates/modsec/tests/rule_logdata_colon_copy.rs`；保留 `current_rule_dynamic_logdata.rs` 中原有控制。测试断言命中/未命中、缺失/存在空值、周围字面量、前后动作效果、后续阶段使用、保留消息及 Observer 事件。
- 证据：物理输入、C++ 源码、原版 v3.0.17 来源说明、夹具生成器、原始/重放原生结果及 Rust 前后输出均保存在 `verification/gaps/T-1763/`。哈希、来源与详细局限见 `REPORT.md` 和 `provenance.txt`。
- 原生实测：精确 kumquat 规则命中后 TX.copy 存在且为空；主规则 logdata 及 phase-1/phase-3 回读仍为空；phase-3 存在性见证命中。未命中时 TX.copy 不存在。含当前值、周围文本及动作先后顺序的夹具结果一致。本结论仅涵盖所列夹具。
- 单独的大小写残余：大写成员 `RULE:LOGDATA` 与小写 `RULE:logdata` 不同；原生大写控制即使源字段非空，也得到存在但为空的 copy；Rust 的 TX.copy 也存在且为空。该项作为独立的大小写控制和回归记录；
- 相邻已知问题：原有断言 `dotted_rule_logdata_assignment_keeps_missing_match_strict` 已由公开评论 7767924118 报告在 #881 后的主线上失败；此处保留且未弱化。该失败不归因于本补丁。当前规范拼写行为由独立夹具测试。
