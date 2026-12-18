# 同步分块请求体暂存

本页介绍直接调用 `RequestBodyBuffer::append` 和 `RequestBodySegments` 的暂存方式，而非绑定事务的追加。同一缓冲区也可为 [`Transaction::begin_request_body_append`](../request-body-append.zh-CN.md) 提供合并存储；该会话每次追加均应用普通请求体大小限制。会话完成或析构后，事务仍借用存储；必须等所有此类借用结束后才能清空。


对于分块接收请求体的宿主，可使用调用方拥有的字节暂存区 `RequestBodyBuffer`。将普通借用字节切片（包括空切片）依次追加；请求头阶段成功后，只用 `Transaction::set_request_body` 附加一次 `buffer.as_slice()`，随后只调用一次 `process_request_body`。追加本身不访问事务、不应用限制、不解析字段、不调用观察器，也不求值规则。现有请求体策略仍在正常请求体阶段针对完整拼接结果运行。原有整片路径仍为零拷贝；暂存必然需要将每个追加块复制一次到调用方拥有的连续缓冲区。

事务及请求体决策借用期间，须保持缓冲区有效且不可变。只有所有事务及借用结果结束后才可清空或复用。未附加缓冲区表示未提供请求体；附加空缓冲区表示存在空请求体。分配失败和长度溢出由 `append` 返回，且不会改变缓冲区。附加错误保留既有 `RequestBodyAttachError` 优先级，且事务和缓冲区不变。此接口不提供原生逐次追加时的限制执行、流式处理或有界内存；限制时机差异仍待验证。

```rust
use modsec::{Engine, Request, RequestBodyBuffer};
let rules = Engine.load("SecRuleEngine On\n")?;
let mut staged = RequestBodyBuffer::new();
staged.append(b"fruit=pe")?;
staged.append(b"")?;
staged.append(b"ar")?;
let mut tx = rules.transaction(Request::new("POST"));
tx.process_request_headers()?;
tx.set_request_body(staged.as_slice())?;
let outcome = tx.process_request_body()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

验证命令：`cargo test --locked -p modsec --test request_body_contracts`。整片借用行为和生命周期错误矩阵仍由 `deferred_request_body` 覆盖。本次实现报告未完成 v3.0.17 原生对照；不声称逐次追加状态或读回结果等价。

若宿主已有稳定的片段存储并希望接收时不复制，可使用 `RequestBodySegments<'a>` 跨多次追加保留借用切片，并在请求头阶段成功后、阶段二前调用 `Transaction::set_request_body_segments(&segments, &mut storage)`（仅拼接一次）。支持非 `'static` 切片、空片段及逻辑空请求体；显式附加仍区分未提供与存在但为空。生命周期错误为 `TransactionError::RequestBodyUnavailable`，缓冲区错误为 `TransactionError::RequestBodyBuffer`；顺序错误不会附加正文且可在满足顺序后重试。事务借用调用方缓冲区直至事务销毁，期间缓冲区必须保持不变。完整逻辑请求体会进入常规表单解析、`REQUEST_BODY`、`REQUEST_BODY_LENGTH` 和后续规则；请求感知扩展仍通过现有阶段回调/变量观察已附加正文。本接口与旧辅助器均不流式解析，也不在追加时执行请求体限制。
