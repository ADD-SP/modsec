# Rule-message channel metadata

`MessageByteMetadata::rendered_message_field` and `rendered_data_field` opt in to rendering the two ordinary native error-log fields `[msg "…"]` and `[data "…"]`. They consume original bytes and match v3.0.17 nuanced escaping: msg leaves printable quotes/backslashes literal while data escapes them; both hex-escape controls and non-ASCII bytes. Data is limited to 200 bytes. This API does not render a complete log line: file, line, revision, severity, URI, hostname, transaction ID and other context are unavailable here or out of scope and must not be inferred or synthesized. `None` differs from an empty field. Allocation occurs only when the caller requests rendering.

`Transaction::messages()` remains the broader Rust server-message inspection API, preserving all prior records and observer indexing. `Transaction::retained_messages()` is the ordered native-compatible retained-message projection for supported ordinary rules; `message_visibility()` enumerates that projection and reports the rule's separate audit relevance annotation. `server_log` describes message-channel membership, not a registered callback or emitted bytes. The engine does not emit server-log bytes or serialize audit bytes. `audit_decision()` reports transaction host selection; it is distinct from each message's audit annotation and from emitted-byte parity.

Paired public-API observations against unmodified v3.0.17 for finite ordinary pass/log rules show that ordered `log`/`nolog`/`auditlog`/`noauditlog` actions independently control retained delivery and audit relevance. Thus `nolog,auditlog` can appear in `retained_messages()` while absent from legacy `messages()`, and `noauditlog,log` can be retained but irrelevant. Scope is ordinary supported rules; nonordinary and completed-chain fallbacks retain prior behavior. This is host-semantic projection evidence, not byte-for-byte log or audit serialization parity.

## 中文

`MessageByteMetadata::rendered_message_field` 与 `rendered_data_field` 可按需生成普通原生错误日志中 `[msg "…"]` 和 `[data "…"]` 两个字段；它们保留原始字节输入并匹配 v3.0.17 的不同转义规则：msg 保留可打印的引号和反斜杠，data 则转义它们；两者均将控制及非 ASCII 字节转为十六进制转义。data 字段按 200 字节截断。此 API 不生成整行日志：file、line、revision、severity、URI、hostname、事务 ID 和其他上下文在本记录中不可用或不在范围内，因此不得推断或合成。`None` 与空字段不同。仅当调用方请求渲染时才分配。

`Transaction::messages()` 仍是范围更广的 Rust 服务器消息检查接口，保留既有记录及 observer 索引。对于受支持的普通规则，`Transaction::retained_messages()` 提供有序、兼容原生保留消息的投影；`message_visibility()` 遍历该投影，并报告独立的规则审计相关性注解。`server_log` 表示消息通道成员资格，不表示已注册回调或实际输出字节。引擎不会输出服务器日志字节或序列化审计字节。`audit_decision()` 表示事务级宿主选择，与单条消息审计注解及输出字节一致性不同。

对有限普通 pass/log 规则使用未修改 v3.0.17 公开 API 的配对观测显示，有序的 `log`/`nolog`/`auditlog`/`noauditlog` 动作会分别控制保留投递和审计相关性。因此 `nolog,auditlog` 可出现在 `retained_messages()` 而不出现在旧版 `messages()`；`noauditlog,log` 可保留但不相关。范围限于受支持的普通规则；非普通路径和完成的规则链仍保留既有行为。本结果证明宿主语义投影，不证明日志或审计序列化字节完全一致。
