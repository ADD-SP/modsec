# Multipart 状态

multipart 成功解析后，若 `boundary` 参数带引号，或任一 multipart framing 行使用裸 LF，则 `MULTIPART_STRICT_ERROR` 为 `1`，否则为 `0`。规则也可读取单项事实 `MULTIPART_BOUNDARY_QUOTED`、`MULTIPART_LF_LINE` 和 `MULTIPART_CRLF_LF_LINES`。LF 标志基于已解析的 framing；这些事实按事务隔离，并在请求体处理后可用。严格错误聚合仍不完整：其他原生贡献项（包括 boundary 空白语法、framing 前后数据、折叠/重复头及畸形 part 诊断）尚未表示。multipart 解析失败仍作为有类型的请求体处理错误返回，不会被静默转换为严格错误标志。

规则还可读取 `MULTIPART_UNMATCHED_BOUNDARY`：`2` 表示已解析部分后出现有效终止边界，`0` 表示被接受的空 multipart 形式仅包含终止边界。该值反映内存解析器实际识别的状态；不会合成状态 `1`。解析失败仍以有类型的请求体处理错误返回。

此事实属于单个事务，且仅在 multipart 请求体处理后可用。非 multipart 请求不会合成该值。multipart 文本字段提取仅处理内存输入，不处理文件上传。

解析后的内存 multipart 文件部分可通过 `FILES_SIZES` 按字段标签查询，值为该部分内容的字节长度。重复标签保留多个值；空部分的大小为 `0`。此功能不读取或写入文件，也不会从宿主提供的上传元数据推断标签。正则选择器和文件系统上传处理不在本实现范围内。
