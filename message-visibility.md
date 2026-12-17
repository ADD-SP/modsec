# Rule-message channel metadata

`Transaction::messages()` remains the engine's retained rule-message inspection API. For each returned record, `Transaction::message_visibility()` reports that the record was retained by the Rust server-message path and carries its rule-level `auditlog`/`noauditlog` annotation. This is host-side metadata only: the engine does not emit server-log bytes or serialize audit bytes. `audit_logging_enabled` reports the rule annotation, not native save-message behavior, host audit selection, or emitted-byte parity.

Paired public-API observations against unmodified v3.0.17 show the metadata is not a complete native projection. In particular, `nolog,auditlog` has native retained/callback records but no Rust `messages()` record; `noauditlog,log` has native retained/callback records while the rule annotation suppresses RelevantOnly audit selection. Thus this API must not be used as a native callback/audit-retention selector. Independent audit-only records and ordered native-compatible channel effects remain unimplemented.

## 中文

`Transaction::messages()` 仍是 Rust 引擎保留规则消息的检查接口。`Transaction::message_visibility()` 对每条返回记录报告其由 Rust 服务器消息路径保留，并携带规则级 `auditlog`/`noauditlog` 注解。这只是宿主侧元数据：引擎不会输出服务器日志字节或序列化审计字节。`audit_logging_enabled` 表示规则注解，不代表原生保存消息行为、宿主审计选择或输出字节一致性。

与未修改 v3.0.17 的公开 API 对照表明，该元数据并非完整原生投影。具体而言，`nolog,auditlog` 在原生端有保留记录及回调，但 Rust `messages()` 无记录；`noauditlog,log` 在原生端有保留记录及回调，而规则注解会抑制 RelevantOnly 审计选择。因此，不得将此 API 用作原生回调/审计保留选择器。独立审计记录及有序原生兼容通道效果仍未实现。
