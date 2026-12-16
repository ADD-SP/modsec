# 响应头数量读取

`Transaction::response_headers_count()` 是 Rust 专用的只读宿主访问器，返回事务所接收的响应头条目数。未附加响应头时返回 `None`；附加空集合时返回 `Some(0)`。重复名称和空值条目均各计一项。访问器不复制借用输入，也不运行阶段；响应头仍须像往常一样在 `process_response_headers()` 前附加。

此标量宿主 API 刻意不属于 `Transaction::readback` 选择器：`readback(b"RESPONSE_HEADERS_COUNT")` 仍返回精确的“不支持选择器”错误。它不能与规则侧数字型 `&RESPONSE_HEADERS_COUNT` 混淆。在 v3.0.17 中该规则目标受支持，计算响应头集合基数；规则可见时机遵循阶段语义。不能仅凭拼写相同推断宿主选择器与规则行为相同。

运行 `cargo test --locked -p modsec --test response_headers_count_readback`，检查缺失、已附加空集合、重复/空值计数、借用身份、键控读取及不支持选择器错误。
