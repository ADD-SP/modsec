# 集合计数上的字符串操作符

现有请求头计数选择器和带键的 `&TX:name` 计数支持对十进制字节表示使用已支持的普通字符串操作符，包括 `@streq`、`@contains`、`@beginsWith`、`@endsWith`、`@containsWord`、`@strmatch`、`@within` 和 `@rx`。它们沿用普通操作符、转换及宏展开流程；这些操作符处理字节，而非将基数作为整数判断。数值操作符仍走原有路径且语义不变。其他选择器族和不支持的字符串操作符仍不支持。例如，计数二的字节串是 `2`，不是 `02`。

永久公开 API 回归位于 `cargo test -p modsec --test request_count --locked`。v3.0.17 对照实测范围及局限见 `verification/evidence/count-string/` 和 `verification/evidence/count-rx/`；正则研究仅使用极短数字字面表达式，不构成一般正则兼容性声明。

`crates/modsec/tests/data/count-string/` 中的 v3.0.17 定向公开 API 矩阵记录了普通水果标签及十进制计数 0、1、2、10 的 phase-1 规则消息 ID，并覆盖缺失/存在和重复事务。在该实测矩阵中，单词匹配和子串匹配区分大小写；`@containsWord` 将数字视为单词边界，因此十进制 `10` 会匹配操作数 `0`、`1` 和 `10`。`@within` 按反向子串语义匹配。这些结论仅限于保存的夹具，不代表所有字节输入或操作符族。
