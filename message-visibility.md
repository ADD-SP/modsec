# Rule-message channel metadata

`Transaction::messages()` remains the broader Rust server-message inspection API, preserving all prior records and observer indexing. `Transaction::retained_messages()` is the ordered native-compatible retained-message projection for supported ordinary rules; `message_visibility()` enumerates that projection and reports the rule's separate audit relevance annotation. `server_log` describes message-channel membership, not a registered callback or emitted bytes. The engine does not emit server-log bytes or serialize audit bytes. `audit_decision()` reports transaction host selection; it is distinct from each message's audit annotation and from emitted-byte parity.

Paired public-API observations against unmodified v3.0.17 for finite ordinary pass/log rules show that ordered `log`/`nolog`/`auditlog`/`noauditlog` actions independently control retained delivery and audit relevance. Thus `nolog,auditlog` can appear in `retained_messages()` while absent from legacy `messages()`, and `noauditlog,log` can be retained but irrelevant. Scope is ordinary supported rules; nonordinary and completed-chain fallbacks retain prior behavior. This is host-semantic projection evidence, not byte-for-byte log or audit serialization parity.

## 中文

`Transaction::messages()` 仍是范围更广的 Rust 服务器消息检查接口，保留既有记录及 observer 索引。对于受支持的普通规则，`Transaction::retained_messages()` 提供有序、兼容原生保留消息的投影；`message_visibility()` 遍历该投影，并报告独立的规则审计相关性注解。`server_log` 表示消息通道成员资格，不表示已注册回调或实际输出字节。引擎不会输出服务器日志字节或序列化审计字节。`audit_decision()` 表示事务级宿主选择，与单条消息审计注解及输出字节一致性不同。

对有限普通 pass/log 规则使用未修改 v3.0.17 公开 API 的配对观测显示，有序的 `log`/`nolog`/`auditlog`/`noauditlog` 动作会分别控制保留投递和审计相关性。因此 `nolog,auditlog` 可出现在 `retained_messages()` 而不出现在旧版 `messages()`；`noauditlog,log` 可保留但不相关。范围限于受支持的普通规则；非普通路径和完成的规则链仍保留既有行为。本结果证明宿主语义投影，不证明日志或审计序列化字节完全一致。
