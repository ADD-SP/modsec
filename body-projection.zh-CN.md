# 读取请求体和响应体变量

`REQUEST_BODY` 和 `RESPONSE_BODY` 是无键的 SecLang 字节标量，可单独使用，
也可用于目标并集。`REQUEST_BODY:name` 等带键形式会被拒绝。

`Transaction::readback` 不区分大小写地接受这两个裸名称，返回一个无键的借用值。
处理请求体或响应体之前，该标量为空，即使宿主已经附加后续阶段的字节。
处理后，它包含已检查的请求体或被选中并保留的响应体字节。关闭处理或拒绝时为空；
部分处理时只包含保留的前缀。跳过请求体处理不会发布宿主附加的数据。

使用 `request_body()` / `response_body()` 可查看原始宿主数据，并区分未附加和
显式为空。通用请求体/响应体读回表示规则可见的标量，而不是宿主数据是否存在。
读回不会执行阶段，也不会复制请求体或响应体。

既有请求体 Reject 阶段执行差异仍未关闭；这里不宣称完整的原生兼容性。
参见[复现、证据和限制](verification/body-projection/README.md)及
[差距记录](verification/gaps/BODY-SCALAR-PROJECTION-001.md)。
