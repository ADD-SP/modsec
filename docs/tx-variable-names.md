# Transaction variable names

Rule-language `TX` destinations and selectors accept ASCII letters, digits,
underscores, and internal hyphens, including adjacent hyphens (for example `fruit-label` and `fruit--label`). Names
are case-insensitive; assignments overwrite the same normalized name, and
later selectors and macro readback observe the assigned value. This is a
bounded rule-language spelling, not a general relaxation: the public host
`TransactionState` setters, including direct `apply_setvar*` calls, retain
their stricter identifier validation, and
malformed names such as leading or trailing hyphens remain errors.
The public `TxReference::parse` and host lookup surface likewise retain the
strict host-name grammar; the extended grammar is internal to compiled rules.
This does not change relative TX arithmetic.

In ordinary simple `SecRule` targets, dotted `TX.member` and colon
`TX:member` spellings select the same member. This includes members with
adjacent hyphens (such as `TX.bad--label`) and `TX.matched`. The extension
is limited to rule target parsing: it does not relax host-side getters or
other variable grammars. See [TX member spelling evidence](../verification/gaps/TX-MEMBER-SPELLING-001.md)
for reconstructed cases and the measured v3.0.17 matrix.

Retained ordinary `msg`, `logdata`, and `tag` text also expands `%{TX:member}`
at the same action point as `%{TX.member}`. A prior phase-1 `setvar` is visible;
an absent member contributes an empty string. This applies to dynamic rule text,
not static templates or host-side variable APIs. See [retained text evidence](../verification/gaps/T-1175-retained-tx-colon-text.md)
for the scoped native comparison and controls.

## 事务变量名称

规则语言中的 `TX` 目标和选择器支持 ASCII 字母、数字、下划线及普通内部连字符
（例如 `fruit-label`）。名称不区分大小写；赋值会覆盖规范化后的同名变量，后续
选择器和宏读取可观察到赋值结果。这是规则语言中有界的名称格式，并非普遍放宽：
宿主公开的 `TransactionState` setter（包括直接调用 `apply_setvar*`）仍采用更严格的标识符校验，重复或末尾连字符
等格式错误仍会报错。本变更不影响 TX 相对算术。
公开的 `TxReference::parse` 和宿主 lookup 接口同样保留严格名称语法；扩展语法仅用于
已编译规则。本变更不影响 TX 相对算术。

Measured native v3.0.17 evidence and reconstructed fixtures are recorded in
[TX member spelling evidence](../verification/gaps/TX-MEMBER-SPELLING-001.md).
The historical artifacts were unavailable, so those fixtures are not claimed
as exact reproductions; independent mainline verification remains pending.

保留的普通 `msg`、`logdata` 和 `tag` 文本也会在相同动作时机展开
`%{TX:member}` 与 `%{TX.member}`。较早的 phase-1 `setvar` 可见；缺失成员展开为空字符串。
此行为适用于动态规则文本，不适用于静态模板，也不改变宿主变量 API。范围内原生对照和
控制用例见[保留文本证据](../verification/gaps/T-1175-retained-tx-colon-text.zh-CN.md)。
