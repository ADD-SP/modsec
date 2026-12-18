# 事务局部规则引擎控制

普通 `SecRule` 和 `SecAction` 支持 `ctl:ruleEngine=On`、`Off` 和
`DetectionOnly`（不区分大小写）。非法模式在加载时返回语法错误。
控制不会更改不可变规则集，也不会影响其他事务。

非阻断控制按书写顺序执行，并先于规则的阻断动作执行，不受 `deny`
在动作文本中位置的影响。`DetectionOnly` 继续求值但不阻断；`On`
启用阻断，包括控制动作所在规则本身。`Off` 立即抑制阻断，但当前阶段的
剩余规则仍会执行。后续阶段（包括日志阶段）不再求值规则。
初始为 Off 的事务不会执行控制规则，因此不能自行开启。

`Transaction::rule_engine_mode()` 返回当前事务模式；
`rule_engine_mode_setting()` 仍返回配置来源。
实测范围和排除项见 `verification/gaps/evidence/T2803/REPORT.md`。

第一阶段的控制也决定事务请求体策略的有效模式。显式配置
`SecRequestBodyLimitAction Reject` 时，On 可以拒绝超限请求体，
DetectionOnly 和 Off 不拒绝。省略限额动作的默认行为仍是单独登记的
兼容性差距；本次不更改默认动作。
