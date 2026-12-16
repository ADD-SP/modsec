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
对于分段到达的宿主响应体，可使用 `ResponseBodyBuilder` 在调用方累积字节片段（空片段也可），然后在第 4 阶段前一次性附加其切片。这是调用方持有的完整响应体累积，不是增量规则求值或有界流式处理：完整字节由调用方保留并由事务借用。照常配置响应体 MIME、访问和大小限制；限制在附加后执行第 4 阶段时生效。`attach_response_body` 原有的单次附加及阶段保护仍适用。

若宿主希望在提供完整响应体时立即取得大小限制结果，可在成功处理响应头后调用 `submit_response_body`。它立即返回可选干预状态，但不运行第 4 阶段。`response_body()` 仍返回宿主原始借用字节；`retained_response_body()` 返回引擎视图。此接口为新增能力；单个事务不要同时调用两种响应体 API。MIME、限制和后续阶段行为见[同步提交响应体](response-body-submission.zh-CN.md)。

## Logging 阶段的响应体快照

第 4 阶段检查符合条件的响应体时，事务会保留一个借用视图，其字节范围严格限于响应体大小限制允许的内容。因此使用 `ProcessPartial` 时，第 5 阶段只能看到已检查的前缀；调用方持有的响应体不会改变，`Transaction::response_body()` 仍返回原始输入。该视图仅适用于响应体，并且仅属于当前事务。若第 4 阶段不符合执行条件或响应体访问已禁用，即使附加了响应体，第 5 阶段也不会因此获得该内容。每个事务开始时均没有保留快照。已提供的空响应体仍与未提供响应体不同。
