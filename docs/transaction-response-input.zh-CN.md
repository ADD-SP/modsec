# 在事务中后续提供响应输入

`Transaction::attach_response_headers`、`attach_response_status` 与 `attach_response_protocol` 可在创建请求后、响应头阶段处理前接收宿主响应元数据。`attach_response_protocol` 可在响应头阶段处理前迟到提供借用的协议/版本字节。`attach_response_body` 可独立调用，但必须早于响应体阶段。这样宿主可以按到达时间分别提供响应头/状态和响应体，同时事务保留原请求与 TX 状态。

输入均为借用数据；调用方必须保证切片及其头字段在事务借用期间有效，不会复制字节。`Some(&[])` 表示已提供但为空，与未提供不同。每个字段只能提供一次；若创建事务时已有数据，请使用原有 `Request::with_response_*` 构建器。类型化错误 `ResponseAttachmentError` 区分重复输入与阶段已关闭。对应阶段处理后拒绝附加，避免改变已计算结果。只要借用输入在线程作用域内有效，`Transaction` 仍可转移到作用域线程。

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On")?;
let mut tx = rules.transaction(Request::new("GET"));
tx.process_request_headers()?;
let protocol = b"HTTP/2";
tx.attach_response_protocol(protocol)?;
let body = [0xff, 0x00];
tx.attach_response_body(&body)?;
tx.process_response_body()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```
