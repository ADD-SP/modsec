# 规则匹配原因的类型化表示

`Transaction::message_match_reason(index)` 为受支持的普通规则字面量 `REQUEST_METHOD` 字符串比较提供类型化说明。它保留操作符、字面操作数、主题身份及原始/实际比较字节，调用方无需解析规则消息。本次有限支持不会新增请求字段捕获或日志接收端。

原因与每条匹配普通规则所保存的记录关联；可选的 `message` 文本与原因相互独立。例如，带有 `log` 但没有 `msg` 的匹配规则仍可生成 `message: None` 且带有方法相等原因的记录。未匹配的规则以及使用 `nolog` 的规则不会生成记录。无条件的 `SecAction` 可以生成普通记录，但不会获得虚构的匹配说明。其他变量和操作符暂不支持匹配说明，也不会生成臆造原因。API 不保证说明文本或源码偏移量。

未转换的 `@streq` 仍使用既有 `MatchReason::RequestMethodEquals { method, expected }`。`MatchReason::RequestMethodMatch` 用于字面 `@contains` 及带支持的 `t:uppercase` 的 `@streq`；`original` 与 `transformed` 区分输入方法和实际比较字节，`operator`、`operand`、`subject_name` 标识比较。字段均保留字节。这并不表示整个请求符合更广泛策略，也不新增原始请求捕获。多条规则匹配时，原因仍分别关联其规则记录和事务。

本次增量仅支持单个正向字面方法比较，且无转换或仅 `t:uppercase`。链式/复合条件、否定比较、其他变量/操作符、动态操作数及其他转换不提供说明。不改变消息存储策略、审计渲染、来源信息、observer ABI 或前缀/错误行为。新增事务访问器接收 `Transaction::messages()` 的从零索引并返回 `Option<&MatchReason>`。`RuleMessage` 公开字段不变，兼容下游结构体字面量。字段详情见访问器和 `MatchReason` Rustdoc。
