# Rule source context in messages

## English

When independently declared default-action units are composed with a rule unit,
message source context is attributed to the rule's original source. The displayed
line is therefore the physical line in that unit, not an artificial line in the
combined parser stream. Existing source locations and rule execution semantics
are preserved. This behavior does not promise compatibility for unrelated
message fields or unsupported syntax.

The permanent regression and paired compatibility evidence are tracked in
`verification/gaps/T1739-ORIGIN-LINE-001.md`.

## 中文

将独立声明的默认动作单元与规则单元组合时，消息中的源代码上下文应归属
规则原始来源。因此显示的是该单元中的物理行号，而不是合并解析流中人为
形成的行号。现有源位置和规则执行语义保持不变。本说明不代表其他无关消息
字段或尚不支持语法也已实现兼容。

永久回归测试及成对兼容性证据记录于
`verification/gaps/T1739-ORIGIN-LINE-001.md`。
