# 规则匹配原因的类型化表示

`Transaction::message_match_reason(index)` 为有限范围内成功的普通字面量字符串比较提供类型化说明：`REQUEST_METHOD`，以及未转换的键控 `REQUEST_HEADERS:key @streq`。请求头变体保留所选变量身份、实际匹配值字节和字面操作数，调用方无需解析规则消息。本次有限支持不会新增请求字段捕获或日志接收端。

原因与每条匹配普通规则所保存的记录关联；可选的 `message` 文本与原因相互独立。例如，带有 `log` 但没有 `msg` 的匹配规则仍可生成 `message: None` 且带有方法相等原因的记录。未匹配的规则以及使用 `nolog` 的规则不会生成记录。无条件的 `SecAction` 可以生成普通记录，但不会获得虚构的匹配说明。其他变量和操作符暂不支持匹配说明，也不会生成臆造原因。API 不保证说明文本或源码偏移量。

未转换的 `@streq` 仍使用既有 `MatchReason::RequestMethodEquals { method, expected }`。`MatchReason::RequestHeaderEquals { matched_name, matched, expected }` 仅用于单个正向、非链式字面头部比较且唯一匹配候选的情形。`matched_name` 是求值器选中的键身份，`matched` 是完整匹配字段值，`expected` 是字面操作数；由于说明随消息保留，这些字段均为拥有所有权的字节串。不声称数值字节跨度或原生 `m_reference` 偏移。只有恰有一个匹配候选时才解释重复字段；多个候选匹配时刻意不提供说明。头名称按正常选择规则进行不区分大小写比较，值和操作数字节保持精确。`MatchReason::RequestMethodMatch` 用于字面 `@contains` 及支持的 `t:uppercase` 下的 `@streq`；`original` 与 `transformed` 区分输入方法和实际比较字节。这并不表示整个请求符合更广泛策略，也不新增原始请求捕获。多条规则匹配时，原因仍分别关联其规则记录和事务。

请求头说明不涵盖链式/复合条件、否定、动态操作数、转换、多匹配值或不支持的操作符。可有空值头部候选，但不会虚构空操作数的 `@streq`（加载器会拒绝它）。这些边界不改变规则执行。新增事务访问器接收 `Transaction::messages()` 的从零索引并返回 `Option<&MatchReason>`。`RuleMessage` 公开字段不变，兼容下游结构体字面量。字段详情见访问器和 `MatchReason` Rustdoc。
