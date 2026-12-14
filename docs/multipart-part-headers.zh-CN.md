# Multipart 文本字段请求头

调用 `Transaction::process_request_body` 后，可通过 `Transaction::request_body_arguments()` 读取已解析的普通 multipart 文本字段。每个 `OwnedArgument::part_headers()` 返回该字段原始 part 请求头的可选只读借用字节切片。切片保留原始字节和请求头顺序，包括重复的请求头行；没有 multipart part 请求头的参数来源返回 `None`。数据仍由请求输入持有，视图生命周期受请求借用约束。文件上传不在此接口范围内。

这仅提供宿主侧的已解析请求头视图。`MULTIPART_PART_HEADERS` keyed selector/count 行为尚未实现，编译器/求值器集成留待后续任务。
`OwnedArgument` 是公开结构体。新增公开的 `part_headers` 字段会破坏下游使用结构体字面量构造它的源码兼容性；直接构造的调用方必须初始化新字段。读取该值建议使用访问器。此项增量变更无法保持这些结构体字面量的源码兼容性。
