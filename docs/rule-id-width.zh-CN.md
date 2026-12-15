# 规则标识符宽度

编译后的规则标识符使用公开类型别名 `modsec::RuleId`（`u64`）。本次有意进行公开 API 迁移：`Outcome::Deny::rule_id`、保留的 `RuleMessage::rule_id`、规则和 TX 观察事件、扩展上下文访问器以及 `RuleSet::rule_origin` 参数均从 `u32` 扩宽为 `u64`。下游显式使用 `u32` 字段或绑定的代码需要转换或改用 `RuleId`；不会隐式截断。规则/动作加载、重复检测、元数据更新和执行均比较完整数值。

这不表示所有原生选择器都接受完整标识符范围。静态 `SecRuleRemoveById` 和运行时 `ctl:ruleRemoveById` 使用独立且较窄的选择器投影：非负有符号 32 位十进制操作数。不得通过截断规则标识符来实现它们。当前支持路径中的其他选择器（包括 `SecRuleUpdateActionById` 和 `SecRuleUpdateTargetById`）使用完整规则 ID。原生观测及其限制保存在 `verification/gaps/T860-native-evidence/`；可运行 Rust 回归：`cargo test -p modsec --test phase1 rule_id --locked`。

## 已测边界及剩余范围

原生 v3.0.17 公开 API 证据包含 139 项合成观测，包括 ID `7730636769` 和普通 ID `52004`、完整保留消息 ID、`RULE:id` 回读、重复 ID、选择器边界控制以及静态/运行时移除的不同投影。原始大 ID 回归由 `rule_ids_above_u32_are_preserved_across_compile_and_observation` 表示。原生证据是参与设计者的测量，不是独立验证，也不构成穷尽语义结论。证据还记录任意 u64 极值、链式规则/范围选择器和其他交互尚未测试；这些不属于本次聚焦改动。较窄的移除选择器不会从完整规则标识符概化。
