# keyed Header 的匹配名称行为

直接 keyed `REQUEST_HEADERS` 或 `RESPONSE_HEADERS` 匹配仍采用大小写不敏感查找，而 `MATCHED_VAR_NAME` 返回保留的物理 Header 名称拼写。例如，目标 `REQUEST_HEADERS:x-fruit-stand` 匹配 `X-Fruit-Stand: apple` 时，返回 `REQUEST_HEADERS:X-Fruit-Stand`。此修改仅限直接 keyed 匹配上下文，不改变无键遍历、宏插值优先级或宿主 Header 表示。

回归目标覆盖请求与响应的键控查找、`logdata` 中精确的候选字节、缺失/不匹配控制，以及两种顺序的混合大小写重复项。匹配的物理条目作为匹配候选保留；直接键控名称采用该条目的拼写。断言不改变标量键控查找或无关名称集合遍历。
