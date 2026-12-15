# 同步分块请求体暂存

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

验证命令：`cargo test --workspace --locked -p modsec --test request_body_chunks`。整片借用行为和生命周期错误矩阵仍由 `deferred_request_body` 覆盖。本次实现报告未完成 v3.0.17 原生对照；不声称逐次追加状态或读回结果等价。
