# 自定义操作符

将同步、按字节处理的 `Operator` 实现注册到 `OperatorRegistry`，并传给 `Engine::load_with_operators`。编译后的不可变规则集会持有该实现，因此实现必须满足 `Send + Sync`。旧接口 `evaluate` 仍是必需钩子，返回 `OperatorError`。

若要在事务执行中保留任意提供者错误类型，可重载 `try_evaluate` 并返回 `OperatorFailure::new(cause)`。执行会报告 `TransactionError::OperatorFailure`；`std::error::Error::source` 链可向下转型为具体原因。该失败会中止规则求值，而非视为未匹配或成功。仅实现 `evaluate` 的现有实现仍保持旧 `TransactionError::Operator` 变体及行为。这项 Rust 扩展不声称与原生注册能力等价。

可参阅 [`Operator`](../crates/modsec/src/extension.rs) 上的可执行 API 示例。
