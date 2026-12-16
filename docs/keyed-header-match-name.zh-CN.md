# keyed Header 的匹配名称行为

直接 keyed `REQUEST_HEADERS` 或 `RESPONSE_HEADERS` 匹配仍采用大小写不敏感查找，而 `MATCHED_VAR_NAME` 返回保留的物理 Header 名称拼写。例如，目标 `REQUEST_HEADERS:x-fruit-stand` 匹配 `X-Fruit-Stand: apple` 时，返回 `REQUEST_HEADERS:X-Fruit-Stand`。此修改仅限直接 keyed 匹配上下文，不改变无键遍历、宏插值优先级或宿主 Header 表示。

回归测试 `cargo test -p modsec --test keyed_header_matched_name` 检查保留拼写、另一种物理拼写及不匹配值。
