# 有界的内存 JSON 审计投影

`SecAuditLogFormat JSON` 选择 Rust 的 `AuditLogFormat::Json`。日志阶段完成后，`Transaction::serialize_audit_json` 在内存中生成紧凑 UTF-8 JSON；不执行 I/O，也不分发接收端。本实现仅支持 A/Z 选择。输出采用实测 v3 事务 envelope 及 A/Z 必需成员：`transaction` 中包含 `client_ip`、`time_stamp`、`server_id`、数值型 `client_port`/`host_port`、`host_ip`、`unique_id`、`is_interrupted`、嵌套 request（`method`、`http_version`、`hostname`、`uri`）和 response（`http_code`）。当前 API 将 `AuditTextContext.boundary` 映射为部署身份 `server_id`，将 `transaction_id` 映射为 `unique_id`，并将 `timestamp` 原样映射为 `time_stamp`；请求和响应值取自该事务的宿主事实。缺失事实及非数值或越界端口会返回错误，不会伪造。字符串按 JSON 规则转义。

选择 A/Z 以外的部分会返回 `AuditTextError::UnsupportedSection`；缺少必需事务事实会返回类型化错误。未完成或不符合条件的事务返回 `None`。不序列化可选 body/message 部分。此实现范围有意受限，不宣称完整兼容 ModSecurity JSON。Native 序列化/framing 不变。请使用 `SecAuditLogParts AZ`。仅处理无害合成输入。
