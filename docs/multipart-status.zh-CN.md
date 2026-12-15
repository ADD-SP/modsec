# Multipart 状态

multipart 解析器在成功解析后记录 `boundary` 参数是否带引号。规则可读取 `MULTIPART_BOUNDARY_QUOTED`，以及 `MULTIPART_STRICT_ERROR` 当前支持的贡献项：带引号为 `1`，不带引号为 `0`。这是解析器实际观察到的事实；严格错误聚合变量尚未完整实现 v3.0.17 的标志集合。其他严格错误原因、畸形输入标志及 phase 1 阶段的可用性均未表示。尤其是 multipart 解析失败会作为有类型的请求体处理错误返回，不会被静默转换为严格错误标志。

规则还可读取 `MULTIPART_UNMATCHED_BOUNDARY`：`2` 表示已解析部分后出现有效终止边界，`0` 表示被接受的空 multipart 形式仅包含终止边界。该值反映内存解析器实际识别的状态；不会合成状态 `1`。解析失败仍以有类型的请求体处理错误返回。

此事实属于单个事务，且仅在 multipart 请求体处理后可用。非 multipart 请求不会合成该值。multipart 文本字段提取仅处理内存输入，不处理文件上传。
