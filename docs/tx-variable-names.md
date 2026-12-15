# Transaction variable names

Rule-language `TX` destinations and selectors accept ASCII letters, digits,
underscores, and ordinary internal hyphens (for example `fruit-label`). Names
are case-insensitive; assignments overwrite the same normalized name, and
later selectors and macro readback observe the assigned value. This is a
bounded rule-language spelling, not a general relaxation: the public host
`TransactionState` setter retains its stricter identifier validation, and
malformed names such as repeated/trailing hyphens remain errors. This does not
change relative TX arithmetic.

## 事务变量名称

规则语言中的 `TX` 目标和选择器支持 ASCII 字母、数字、下划线及普通内部连字符
（例如 `fruit-label`）。名称不区分大小写；赋值会覆盖规范化后的同名变量，后续
选择器和宏读取可观察到赋值结果。这是规则语言中有界的名称格式，并非普遍放宽：
宿主公开的 `TransactionState` setter 仍采用更严格的标识符校验，重复或末尾连字符
等格式错误仍会报错。本变更不影响 TX 相对算术。
