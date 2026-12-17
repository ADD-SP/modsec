# 自定义操作符

将同步、按字节处理的 `Operator` 实现注册到 `OperatorRegistry`，并传给 `Engine::load_with_operators`。编译后的不可变规则集会持有该实现，因此实现必须满足 `Send + Sync`。旧接口 `evaluate` 仍是必需钩子，返回 `OperatorError`。

若要在事务执行中保留任意提供者错误类型，可重载 `try_evaluate` 并返回 `OperatorFailure::new(cause)`。执行会报告 `TransactionError::OperatorFailure`；`std::error::Error::source` 链可向下转型为具体原因。该失败会中止规则求值，而非视为未匹配或成功。仅实现 `evaluate` 的现有实现仍保持旧 `TransactionError::Operator` 变体及行为。这项 Rust 扩展不声称与原生注册能力等价。

可参阅 [`Operator`](../crates/modsec/src/extension.rs) 上的可执行 API 示例。

## 集合计数条件

已注册的自定义操作符也可用于普通 `SecRule` 中既有支持的 `&` 集合计数选择器。操作符接收计数的十进制字节表示（应用规则转换后）以及通常展开的操作数；条件否定仍作用于其布尔结果。其他不支持的内置计数操作符和选择器族仍不支持，本功能不扩展计数语法。自定义 Rust 行为不声称与原生实现等价。参见 `tests/grouped_sources/custom_count_operator.rs` 中的公开 API 回归。
