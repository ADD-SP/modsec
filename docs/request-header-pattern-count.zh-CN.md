# 按模式统计请求头

`&REQUEST_HEADERS:/pattern/` 和 `&REQUEST_HEADERS_NAMES:/pattern/` 会统计名称匹配斜杠分隔选择器的物理请求头出现次数。匹配采用普通选择器默认的大小写不敏感规则，并支持内联 PCRE 修饰符。重复字段分别计数；名称集合计数不受字段值影响。没有匹配字段、请求头集合缺失以及新事务中没有对应字段时，计数均为零。字面键控选择器保持原有行为。

`MATCHED_VAR_NAME` 使用正则形式（`REQUEST_HEADERS:regex(pattern)` 或 `REQUEST_HEADERS_NAMES:regex(pattern)`），与数值 `MATCHED_VAR` 分开报告。本变更仅涉及普通请求头计数选择器；不改变响应行为或其他计数族。

回归测试：`cargo test -p modsec --test request_count headers::ordinary_request_header_pattern_counts_physical_occurrences_and_metadata --locked`。
