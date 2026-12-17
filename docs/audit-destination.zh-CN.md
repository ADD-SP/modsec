# 审计日志目标路由

`SecAuditLogType Serial` 和 `SecAuditLog <目标>` 会作为不可变元数据保存在 `RuleSet` 中。带引号的目标保留引号内文本（包括空格）。目前只支持 `Serial`；不支持的模式和格式错误的目标会导致规则加载失败。未配置目标时保持为空。各规则集的配置彼此隔离。

引擎不会打开配置的目标，也不会为审计输出执行文件系统或网络 I/O。`dispatch_audit_record` 仍可接收调用方生成的字节。若要传递引擎实际选中的事实，宿主可调用 `Transaction::dispatch_audit_facts` 并提供 `AuditFactsSink`；仅在 `process_logging` 已确定符合条件且配置了目标时，同步传递借用的 `FinalizedAuditRecord` 和目标元数据。视图仅在回调期间有效；需要长期保留的字段应由宿主复制。目标缺失、事务不符合条件或尚未完成日志阶段时不会调用 sink。sink 错误原样返回。此类型化投影省略不支持的分段和不可用事实，不是序列化输出，也不声称字节格式兼容。

选择 H 段时，`AuditLogSection::messages` 与 `message_logdata_bytes` 按消息出现顺序一一对应；重复规则标签也各自保留。`None` 表示该消息未提供 logdata，`Some(Vec::new())` 表示存在空值。可用 `Option::as_deref` 将保留的向量借用为字节切片。字节视图保留各阶段普通规则消息展开后的原始字节（包括非 UTF-8 输入），并借用事务保留的数据；现有 `RuleMessage::logdata` 仍是有损显示字符串。UTF-8 值也以字节形式保留，因此 H 不会将内部空存储标记误作非空 logdata。未选择 H 时不提供这两个视图。不会从显示字符串反向重建非 UTF-8 数据。

为保持源代码兼容，逐次出现的上下文以及原始文本和标签字节通过独立借用投影 `Transaction::finalized_audit_messages()`（`FinalizedAuditMessages`）提供；不会向公开结构体 `AuditLogSection` 添加字段。审计尚未完成时方法返回 `None`；`selected` 标志可区分未选择 H 与已选择但为空的 H。
