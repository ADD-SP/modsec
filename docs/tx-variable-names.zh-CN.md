# 事务变量名称

规则语言中的 `TX` 目标和选择器支持 ASCII 字母、数字、下划线及内部连字符，包括相邻连字符（例如 `fruit-label` 和 `fruit--label`）。名称不区分大小写；赋值会覆盖规范化后的同名变量，后续选择器和宏读取可观察到赋值结果。这是规则语言中有界的名称格式，并非普遍放宽：宿主公开的 `TransactionState` setter（包括直接调用 `apply_setvar*`）仍采用更严格的标识符校验，开头或末尾连字符等格式错误仍会报错。公开的 `TxReference::parse` 和宿主 lookup 接口同样保留严格名称语法；扩展语法仅用于已编译规则。本变更不影响 TX 相对算术。

在普通简单的 `SecRule` 目标中，点号写法 `TX.member` 与冒号写法
`TX:member` 选择同一成员，包括连续连字符名称（如 `TX.bad--label`）和
`TX.matched`。此扩展仅限规则目标解析，不放宽宿主 getter 或其他变量语法。
重建用例及实测 v3.0.17 矩阵见
[TX 成员拼写证据](../verification/gaps/TX-MEMBER-SPELLING-001.zh-CN.md)。
