# 请求路径标签

`REQUEST_FILENAME` 和 `REQUEST_BASENAME` 使用 `?` 之前经过百分号解码的请求目标路径，与 v3.0.17 `processURI` 的普通行为一致。解码后的路径没有分隔符，或末尾组件为空（包括尾随斜杠）时，`REQUEST_BASENAME` 不存在。`REQUEST_URI_PATH` 仍是原始路径字节；`REQUEST_URI_RAW` 仍是完整原始目标。因此文件名标签可能分配自有字节，而原始 URI 字段保持借用。本实现不会访问文件系统，也不会将标签映射到文件系统路径。畸形转义和特殊 URI 形式尚未确认兼容性。
