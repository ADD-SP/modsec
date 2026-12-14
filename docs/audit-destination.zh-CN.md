# 审计日志目标路由

`SecAuditLogType Serial` 和 `SecAuditLog <目标>` 会作为不可变元数据保存在 `RuleSet` 中。带引号的目标保留引号内文本（包括空格）。目前只支持 `Serial`；不支持的模式和格式错误的目标会导致规则加载失败。未配置目标时保持为空。各规则集的配置彼此隔离。

引擎不会打开配置的目标，也不会为审计输出执行文件系统或网络 I/O。宿主可检查 `RuleSet::audit_destination()`，并将调用方生成的记录交给自主管理的 `AuditSink`，通过 `Transaction::dispatch_audit_record` 分发。只有事务审计判定符合条件且配置了目标时才会分发。记录序列化、交付错误和 sink 生命周期由宿主负责；此 API 不声称与 ModSecurity 原生序列化行为完全一致。
