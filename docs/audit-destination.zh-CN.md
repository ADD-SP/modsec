# 审计日志目标路由

`SecAuditLogType Serial` 和 `SecAuditLog <目标>` 会作为不可变元数据保存在 `RuleSet` 中。带引号的目标保留引号内文本（包括空格）。目前只支持 `Serial`；不支持的模式和格式错误的目标会导致规则加载失败。未配置目标时保持为空。各规则集的配置彼此隔离。

引擎不会打开配置的目标，也不会为审计输出执行文件系统或网络 I/O。`dispatch_audit_record` 仍可接收调用方生成的字节。若要传递引擎实际选中的事实，宿主可调用 `Transaction::dispatch_audit_facts` 并提供 `AuditFactsSink`；仅在 `process_logging` 已确定符合条件且配置了目标时，同步传递借用的 `FinalizedAuditRecord` 和目标元数据。视图仅在回调期间有效；需要长期保留的字段应由宿主复制。目标缺失、事务不符合条件或尚未完成日志阶段时不会调用 sink。sink 错误原样返回。此类型化投影省略不支持的分段和不可用事实，不是序列化输出，也不声称字节格式兼容。
