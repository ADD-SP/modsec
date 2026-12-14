# Multipart 文本字段请求头

调用 `Transaction::process_request_body` 后，可通过 `Transaction::request_body_arguments()` 读取已解析的普通 multipart 文本字段。可使用 `Transaction::request_body_argument_part_headers(index)` 按参数索引读取原始 part 请求头的可选只读借用字节切片。切片保留原始字节和请求头顺序，包括重复的请求头行；没有 multipart part 请求头的参数来源或无效索引返回 `None`。数据仍由请求输入持有，视图生命周期受请求借用约束。文件上传不在此接口范围内。

这仅提供宿主侧的已解析请求头视图。`MULTIPART_PART_HEADERS` keyed selector/count 行为尚未实现，编译器/求值器集成留待后续任务。
`OwnedArgument` 保留原有公开字段（`name` 和 `value`），因此既有结构体字面量构造仍保持源码兼容。请求头事实由各事务单独保存，并按参数索引提供读取。
