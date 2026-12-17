# 分段响应体

`Transaction::submit_response_body_segments` 将借用片段完成到调用方拥有的 `RequestBodyBuffer`，再提交为一个完整响应体。这是同步暂存，不是流式解析：第 4 阶段只看到拼接后的完整字节，因此跨片段边界的标签可正常匹配。Content-Type 和已附加状态码保持不变。缓冲区必须保持有效且不可变，直到事务销毁；`Transaction::response_body()` 与保留体视图均借用该缓冲区。未提供响应体（`None`）不同于已提交的空响应体（`Some(&[])`）。

片段列表借用宿主的非 `'static` 切片。单片段直接借用，不发生复制；多片段仅拼接一次到调用方存储。空片段列表会提交空响应体而不使用存储，因此事务保持现有连续体 API 的生命周期契约。顺序错误或重复提交以 `ResponseSegmentError::Attachment(ResponseAttachmentError::...)` 类型报告；分配或长度错误为 `ResponseSegmentError::Buffer`。失败操作不会附加响应体，可用新存储重试。事务存活期间不得修改或清空存储。

使用 `RUSTFLAGS='-D warnings' cargo test --locked -p modsec --test early_response_headers response_body_contracts::response_body_submission` 运行隔离回归。
