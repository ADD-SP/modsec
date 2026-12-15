# 阶段观察器

`RuleSet::with_phase_observer` 注册同步 `Observer`，用于观察请求头阶段边界及实际执行的普通第一阶段规则。`Observer: Send + Sync`；规则集内事务共享观察器实例，状态应使用互斥锁或原子类型保护。

每个实际求值的普通规则会收到 `RuleEvent`，包含 `rule_id`、最终 `matched`，以及仅在该规则导致拒绝时设置的 `intervention` 状态码。未匹配事件在谓词求值后发出；匹配事件在动作结束后发出；拒绝事件在返回干预前发出。被阶段过滤、移除、skip/skipAfter 或先前拒绝跳过的规则不产生事件。规则条件、操作符或动作发生错误时，不产生该规则的完成事件。规则链按顶层规则报告，不表示每个链环节。当前不观察其他阶段或宿主返回后的状态变化。回调不接收请求字节，也不重新求值。

以下示例展示类型化结果（crate Rustdoc 中的示例包含可编译的注册代码和断言）：

```text
RuleEvent { rule_id: 7001, matched: false, intervention: None } // 未匹配
RuleEvent { rule_id: 7002, matched: true, intervention: Some(403) } // 拒绝命中
```

回调 panic 在 unwind 模式下会被捕获，不影响引擎；panic=abort 无法捕获。借用的请求输入在事务生命周期内有效，无需 `'static`。
