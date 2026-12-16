# Request protocol and request line

`Request::with_protocol` borrows the host's protocol token/version. The request
selectors expose `REQUEST_PROTOCOL` as `HTTP/` plus that value, matching the
v3.0.17 `processURI` representation. Both `1.1` and `HTTP/1.1` inputs are
accepted without inventing a protocol when none was supplied. Macro expansion in ordinary
rule text (including TX assignments, `msg`, and `logdata`) uses the same normalization,
so an already-prefixed host value is not emitted as `HTTP/HTTP/1.1`. This convenience
input does not change the native `processURI` contract, whose version argument is numeric.

`REQUEST_LINE` uses a complete borrowed line provided by
`Request::with_request_line` when available. Otherwise it is composed from the
borrowed method and request-target plus protocol only when the host supplied a
protocol. The URI and query bytes are not parsed or rewritten. With no complete
line or protocol, the selector is absent. These request selectors are available
to normal request phases; they do not synthesize response-phase data.

## 请求协议与请求行

`Request::with_protocol` 借用宿主提供的协议令牌/版本。请求变量
`REQUEST_PROTOCOL` 会将其表示为 `HTTP/` 加该值，与 v3.0.17
`processURI` 的表示一致。`1.1` 和 `HTTP/1.1` 均可输入；未提供协议时不会猜测。
普通规则文本中的宏展开（包括 TX 赋值、`msg` 与 `logdata`）采用相同规范化，
因此已带前缀的宿主值不会变成 `HTTP/HTTP/1.1`。此宿主便利写法不改变原生
`processURI` 的契约；其版本参数为数字版本。

若宿主通过 `Request::with_request_line` 提供了完整请求行，`REQUEST_LINE`
会直接借用该行。否则，仅在宿主提供协议时，才由借用的方法、请求目标和协议组合。
URI 和查询字节不会解析或改写。既没有完整请求行也没有协议时，该变量缺失。
这两个请求变量可用于正常请求阶段，不会合成响应阶段数据。
