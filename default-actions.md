# Default actions / 默认动作

## English

`modsec::defaults::lower` lowers a quoted `SecDefaultAction` body into a typed,
phase-specific policy. The initial semantic slice supports phases 1–5,
`pass`/`deny`/`block`, `log`/`nolog`, `auditlog`/`noauditlog`, and ordered `t:`
transformations. A second quoted argument may supply additional actions.
Unsupported actions and malformed arguments return a structured error. This
component is not yet wired into the top-level rule compiler.

`inherit` applies supported rule-level disruptive, logging and transformation
overrides to a default policy. It does not compile arbitrary rule actions.

## 中文

`modsec::defaults::lower` 将带引号的 `SecDefaultAction` 内容降低为带类型的
分阶段策略。当前语义切片支持阶段 1–5、`pass`/`deny`/`block`、
`log`/`nolog`、`auditlog`/`noauditlog` 以及按顺序排列的 `t:` 转换函数。
第二个带引号的参数可提供附加动作。遇到不支持的动作或格式错误时返回结构化错误。
此组件尚未接入顶层规则编译器。

`inherit` 将规则级中断、日志和转换覆盖应用于默认策略；它不会编译任意规则动作。
