# Keyed header-name macros

`REQUEST_HEADERS_NAMES:<key>` and `RESPONSE_HEADERS_NAMES:<key>` are keyed
lookups over the corresponding retained header names. They produce the stored
header-name bytes (not the value), preserve the spelling of the matching
header, and produce an empty byte string when the key is absent. Key matching
is ASCII case-insensitive. Response header names are not available during
request-header processing; evaluate them in a response-capable phase.

The expansion is available in retained rule `msg`/`logdata` metadata and in
`setvar` RHS values. A later rule can read a TX value assigned by an earlier
rule. Each transaction retains its own request and response headers.

The Rust integration regression is
`cargo test -p modsec --test header_name_selectors --locked`; retained request
message/logdata and TX behavior is additionally covered by
`rule_messages::keyed_header_name_macros_expand_in_retained_logdata_and_tx_assignment`.
The selector tests also ensure a header value that resembles a name is not
mistaken for the selected header key.

## 中文

`REQUEST_HEADERS_NAMES:<key>` 和 `RESPONSE_HEADERS_NAMES:<key>` 分别对保留的
请求头名和响应头名进行键查询。结果是匹配头名的原始字节（不是头值），并保留
实际头名的大小写；键不存在时结果为空字节串。键匹配不区分 ASCII 大小写。
请求头阶段尚无响应头名；应在可读取响应数据的阶段求值。

该宏可用于保留的规则 `msg`/`logdata` 元数据以及 `setvar` 右值。后续规则可以
读取前一规则写入 TX 的值。每个事务独立保留自己的请求头和响应头。

Rust 集成回归命令为
`cargo test -p modsec --test header_name_selectors --locked`；保留的请求消息、
logdata 和 TX 行为另由
`rule_messages::keyed_header_name_macros_expand_in_retained_logdata_and_tx_assignment`
覆盖。选择器测试也验证：内容恰好像头名的头值不能冒充匹配的头名。
