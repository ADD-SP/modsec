# 有界的内存 JSON 审计投影

`SecAuditLogFormat JSON` 选择 Rust 的 `AuditLogFormat::Json` 配置。日志阶段完成后调用 `Transaction::serialize_audit_json` 获取紧凑 UTF-8 JSON 字节；该方法不执行 I/O，也不分发到接收端。本增量仅支持选择 A/Z。对象包含调用方提供的时间戳和事务标签，以及该事务的远端/服务端地址和端口事实。此 JSON 投影不使用 boundary 字段。除 A/Z 外的任何已选部分都会返回 `AuditTextError::UnsupportedSection`；连接事实不可用、时间戳无效或 UTF-8 无效时返回类型化错误。未完成或不符合条件的事务返回 `None`。

这是有界的 Rust API，不表示完整兼容 ModSecurity JSON 模式或通用 JSON 格式。Native 序列化及其 framing 保持不变。请使用 `SecAuditLogParts AZ` 选择受支持子集。仅使用合成的普通输入。
