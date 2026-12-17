# 标识符与阶段动作关键字大小写

普通 `SecRule` 和 `SecAction` 动作列表中的内置 `id`、`phase` 动作名称不区分 ASCII 大小写。例如，`iD:93101,pHaSe:2` 与 `id:93101,phase:2` 等效。参数不会被改写：标识符仍按数字处理，阶段值遵循既有语义。本规则不会使其他动作名称也变为大小写不敏感；不支持的名称仍会导致加载失败。动作顺序和自定义动作注册行为不变。

回归测试位于 `crates/modsec/tests/arguments/keyword_case.rs`。与原版 v3.0.17 的差分确认（包括所有来源加载路径）尚待完成；参见 `verification/gaps/ACTION-ID-PHASE-CASE-001.md`。
