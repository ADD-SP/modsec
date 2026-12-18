# 有界的内存 JSON 审计投影

`SecAuditLogFormat JSON` 选择 Rust 的 `AuditLogFormat::Json`。日志阶段完成后，`Transaction::serialize_audit_json` 在内存中生成紧凑 UTF-8 JSON；不执行 I/O，也不分发接收端。支持普通事务的 A/B/C/E/F/H/Z 投影。D/G/I/J/K 不选择任何 JSON 字段，与原生 JSON 一致（不同于 Native 分帧）。输出采用实测 v3 事务 envelope 及 A/Z 必需成员：`transaction` 中包含 `client_ip`、`time_stamp`、`server_id`、数值型 `client_port`/`host_port`、`host_ip`、`unique_id`、`is_interrupted`、嵌套 request（`method`、`http_version`、`hostname`、`uri`）和 response（`http_code`）。当前 API 将 `AuditTextContext.boundary` 映射为部署身份 `server_id`，将 `transaction_id` 映射为 `unique_id`，并将 `timestamp` 原样映射为 `time_stamp`；请求和响应值取自该事务的宿主事实。缺失事实及非数值或越界端口会返回错误，不会伪造。字符串按 JSON 规则转义。

缺少必需事务事实会返回类型化错误。未完成或不符合条件的事务返回 `None`。B 和 F 添加有序的请求/响应 `headers` 对象，保留重复名称、原始大小写和值。C/E 添加正文，H 使用已有的有限投影添加 producer/messages。请求头的非打印/非 ASCII 字节转换为可见的 `\xhh` 序列；响应头要求 UTF-8，并使用普通 JSON 转义。选择 F 但宿主未提供响应头事实时返回 `MissingSectionFacts(F)`；显式提供空切片时生成空对象。响应 E 正文先于 http_code，随后为 F 响应头。此实现范围有意受限，不宣称完整兼容 ModSecurity JSON。Native 序列化/framing 不变。普通完整事务可使用默认 `ABCFHZ` 和推荐 `ABIJDEFHZ` 选择。配对证据和排除范围见 `verification/audit-json-sections/REPORT.md`。仅处理无害合成输入。

上述显式上下文 API 的严格契约保持不变。自动配置式 JSON 写入器另按实测原版初始连接和响应头集合输出；
详见[配置式审计](configured-audit.zh-CN.md)。
