# 规则匹配原因的类型化表示

`Transaction::message_match_reason(index)` 为受支持的普通规则场景 `REQUEST_METHOD @streq <literal>` 提供类型化说明。它以字节形式保留方法和比较操作数，调用方无需解析人类可读的规则消息来识别此匹配。本次有限支持不会新增请求字段捕获或日志接收端。

原因与每条匹配普通规则所保存的记录关联；可选的 `message` 文本与原因相互独立。例如，带有 `log` 但没有 `msg` 的匹配规则仍可生成 `message: None` 且带有方法相等原因的记录。未匹配的规则以及使用 `nolog` 的规则不会生成记录。无条件的 `SecAction` 可以生成普通记录，但不会获得虚构的匹配说明。其他变量和操作符暂不支持匹配说明，也不会生成臆造原因。API 不保证说明文本或源码偏移量。

公开值为 `MatchReason::RequestMethodEquals { method, expected }`。两个字段均保留字节：`method` 是请求方法，`expected` 是 `@streq` 的字面操作数。这并不表示整个请求符合更广泛的策略，也不会新增原始请求捕获。即使多条规则匹配，原因仍分别关联各自规则记录和事务。

本次增量仅支持简单的 `REQUEST_METHOD @streq <literal>` 说明。链式或复合条件、否定比较、其他变量/操作符及其他转换均不提供说明。此功能不改变规则消息存储策略、审计日志渲染、来源信息或前缀/错误行为。新增的事务访问器接收 `Transaction::messages()` 中从零开始的索引，并返回 `Option<&MatchReason>`。`RuleMessage` 公开结构体字段保持不变，因此兼容下游结构体字面量。类型化字段详情请参阅访问器和 `MatchReason` Rustdoc。
