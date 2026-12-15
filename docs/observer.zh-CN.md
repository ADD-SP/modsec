# 阶段观察器

`RuleSet::with_phase_observer` 注册同步 `Observer`。事件报告事务阶段 1–5（请求头、请求体、响应头、响应体和日志）的开始与完成，包括响应体提前返回和日志错误。完成结果为 `Continue`、`Intervene` 或 `Error`；重复调用阶段 API 会报告该次调用结果，但规则求值保持幂等。事件遵循处理顺序，不包含请求、响应、规则或日志内容。

观察器还会收到实际求值的普通第一阶段规则的 `RuleEvent`，包含 `rule_id`、最终 `matched`，以及仅在该规则导致拒绝时设置的 `intervention` 状态码。未匹配事件在谓词求值后发出；匹配事件在动作结束后发出；拒绝事件在返回干预前发出。被阶段过滤、移除、skip/skipAfter 或先前拒绝跳过的规则不产生事件。条件、操作符或动作错误不会报告已完成的逐规则结果。规则链仅报告顶层规则结果，不包括各链环节。其他阶段及宿主接收结果后的变更不在观察范围内。不会暴露请求字节，也不会重新求值规则。

`Observer: Send + Sync`，同一不可变规则集的多个事务共享一个注册实例。观察器自有的可变状态需自行同步。回调在处理线程同步执行。Rust 展开模式下回调 panic 会被捕获，不影响引擎结果（panic-abort 仍会终止进程）。

示例结果：

```text
RuleEvent { rule_id: 7001, matched: false, intervention: None } // 未匹配
RuleEvent { rule_id: 7002, matched: true, intervention: Some(403) } // 拒绝命中
```

借用的请求输入在事务生命周期内有效，无需 `'static`。运行示例：`cargo run -p modsec --example observer_phases`。
