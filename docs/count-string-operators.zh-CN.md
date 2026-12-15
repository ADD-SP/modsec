# 集合计数上的字符串操作符

现有请求头计数选择器和带键的 `&TX:name` 计数支持对十进制字节表示使用已支持的普通字符串操作符，包括 `@streq`、`@contains`、`@beginsWith`、`@endsWith`、`@containsWord`、`@strmatch`、`@within` 和 `@rx`。它们沿用普通操作符、转换及宏展开流程；这些操作符处理字节，而非将基数作为整数判断。数值操作符仍走原有路径且语义不变。其他选择器族和不支持的字符串操作符仍不支持。例如，计数二的字节串是 `2`，不是 `02`。

永久公开 API 回归位于 `cargo test -p modsec --test request_count --locked`。v3.0.17 对照实测范围及局限见 `verification/evidence/count-string/` 和 `verification/evidence/count-rx/`；正则研究仅使用极短数字字面表达式，不构成一般正则兼容性声明。
