# 请求标量变量计数

`SecRule` 计数选择器将受支持的请求标量变量视为一个值，而不是按字节数计数。实测支持的选择器为 `&REQUEST_METHOD`、`&REQUEST_URI`、`&REQUEST_URI_RAW` 和 `&QUERY_STRING`。例如，`&REQUEST_METHOD "@eq 1"` 对 `HEAD` 及其他提供的方法值均匹配。没有查询分隔符与显式空查询字符串均为一个标量值。带键形式会被拒绝。本支持不声称与缺失的 `REQUEST_PROTOCOL` 行为兼容。

参见[本范围的兼容性证据与限制](../verification/gaps/REQUEST-SCALAR-COUNT-001.md)。
