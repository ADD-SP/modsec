# 延后提供请求体

启用的事务在 `process_request_headers()` 完成并返回 `Outcome::Continue`、且尚无请求体时，可在调用 `process_request_body` 前通过 `set_request_body` 一次性提供完整的借用字节切片。切片不会复制，必须比事务活得更久。原有 `Request::with_request_body` 仍然可用；已提供的空切片与未提供请求体不同。访问器保留精确字节（包括 NUL 和非 UTF-8 字节），附加请求体不会重置事务变量或观察器身份。

请求头处理完成前、阶段一干预后、引擎禁用时、请求体/后续阶段处理后，或终止性处理错误后附加请求体，都会返回类型化的 `TransactionError::RequestBodyUnavailable`，且不改变请求。通过 `Request` 构建器提供的请求体（包括空请求体）不可替换。发生干预后宿主应停止处理；本接口不支持流式或分块输入。

```rust
use modsec::{Engine, Outcome, Request};
let rules = Engine.load("SecRuleEngine On\n").unwrap();
let body = b"fruit=pear";
let mut tx = rules.transaction(Request::new("POST"));
assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
assert_eq!(tx.request_body(), None);
tx.set_request_body(body).unwrap();
assert_eq!(tx.request_body(), Some(body.as_slice()));
assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
```

## 干预之后继续提供宿主输入

`Transaction::attach_request_body` 是独立的宿主附加接口，允许在请求头干预后或
`SecRuleEngine Off` 时继续提供字节。应在请求头之后、任何请求体或后续阶段之前
调用。它借用精确字节，不复制、解析、更改模式或清除先前干预。后续阶段行为不变。
执行失败、重复附加和过晚附加仍然返回错误。`set_request_body` 和片段辅助接口保留
其更严格的、未中断且启用引擎的事务契约。
