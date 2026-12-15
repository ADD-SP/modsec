# Multipart 文本字段请求头

调用 `Transaction::process_request_body` 后，可通过 `Transaction::request_body_arguments()` 读取已解析的普通 multipart 文本字段。可使用 `Transaction::request_body_argument_part_headers(index)` 按参数索引读取原始 part 请求头的可选只读借用字节切片。切片保留原始字节和请求头顺序，包括重复的请求头行；没有 multipart part 请求头的参数来源或无效索引返回 `None`。数据仍由请求输入持有，视图生命周期受请求借用约束。文件上传不在此接口范围内。

已解析的 part 请求头切片也会保留至后续请求阶段。规则可在阶段 2 之后选择 `MULTIPART_PART_HEADERS`（包括 keyed selector 和 count）；规则侧视图与上述宿主访问器相互独立。重新附加的是事务中已解析的视图，不会再次解析请求体。普通 multipart 文本字段名也可在后续阶段通过 keyed `MULTIPART_NAME` 规则直接选择；此范围不包括文件 part。
`OwnedArgument` 保留原有公开字段（`name` 和 `value`），因此既有结构体字面量构造仍保持源码兼容。请求头事实由各事务单独保存，并按参数索引提供读取。
