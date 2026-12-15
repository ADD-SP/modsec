# 阶段观察器

`RuleSet::with_phase_observer` 注册同步 `Observer`。事件报告事务阶段 1–5（请求头、请求体、响应头、响应体和日志）的开始与完成，包括响应体提前返回和日志错误。完成结果为 `Continue`、`Intervene` 或 `Error`；重复调用阶段 API 会报告该次调用结果，但规则求值保持幂等。事件遵循处理顺序，不包含请求、响应、规则或日志内容。

`Observer: Send + Sync`，同一不可变规则集的多个事务共享一个注册实例。观察器自有的可变状态需自行同步。回调在处理线程同步执行。Rust 展开模式下回调 panic 会被捕获，不影响引擎结果（panic-abort 仍会终止进程）。本扩展不提供逐规则跟踪或宿主返回后的结果变化通知。

运行示例：`cargo run -p modsec --example observer_phases`。
