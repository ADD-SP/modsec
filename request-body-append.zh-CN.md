# 请求体分块追加作用域

`Transaction::begin_request_body_append(&mut RequestBodyBuffer)` 在请求头处理后、任何请求体或后续阶段调用前，开启同步且独占的输入会话。现有 `submit_request_body`、`attach_request_body`、`set_request_body` 和调用方 `RequestBodySegments` 暂存行为不变。新会话与暂存不同：**每次追加立即应用配置的普通请求体大小限制**。

```rust
use modsec::{Engine, Request, RequestBodyBuffer};
let rules = Engine.load("SecRuleEngine On\nSecRequestBodyLimit 8\nSecRequestBodyLimitAction Reject\n")?;
let mut storage = RequestBodyBuffer::new(); // 生命周期必须覆盖事务
let mut tx = rules.transaction(Request::new("POST"));
tx.process_request_headers()?;
let mut input = tx.begin_request_body_append(&mut storage)?;
input.append(b"bana")?;
let crossing = input.append(b"naaaa")?;
assert_eq!(crossing.retained_len, 4);
assert_eq!(crossing.intervention_status, Some(403));
input.finish();
// 除非宿主明确决定继续，否则遇到干预应停止。
assert_eq!(tx.request_body(), Some(b"bana".as_slice()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## 所有权和生命周期

- 首个非空保留切片保持借用；空块或被丢弃块不触发复制。第二个非空保留切片才合并到调用方可复用存储，后续保留字节以可返回错误的方式扩展该存储。
- 合法会话开始时清空存储；生命周期检查失败不修改存储。事务借用期间，所有切片和存储必须存活且不可变。该保守生命周期也覆盖已复制的块。
- `body()` 读取当前保留前缀。`finish()` 或正常析构前，事务保持独占借用；二者都无分配地附加同一份保留字节，不执行阶段。析构**不是**回滚。未追加则保持请求体缺失；追加空块产生存在但为空的请求体。已完成且存在的请求体不可重开或替换。遗忘会话会跳过最终附加，不能作为取消操作（追加标记与通知已发生）。
- 强类型附加错误区分未处理请求头、请求体已存在及过晚输入。阶段一干预或任何请求体/后续阶段调用均关闭窗口，包括未实际执行规则的调用。与单次提交 API 一样，Off 模式允许追加。未新增异步运行时、全局锁或 unsafe 代码。

## 追加与阶段处理

限制内，普通分块输入和整体输入内容相同。等于限制可接受；零表示无限制。限制为 8 时，Reject 下整体 `bananaaaa` 保留空内容，而 `bana` 再 `naaaa` 保留 `bana`。越界块被整个省略而非截短。Reject 仅在 Engine On 请求 403；未声明动作同样省略块但不请求干预。ProcessPartial 只保留剩余容量的前缀，越界时报告 `append_succeeded = false`。返回的 `retained_len` 是累计长度。恰好达到限制时，空块追加仍成功。Reject 后续能容纳的块仍可保留；INBOUND_DATA_ERROR 对后续阶段保持置位。Off/DetectionOnly 抑制追加干预，但不改变保留策略。宿主必须检查每次追加结果。

追加不运行规则、不调用处理器解析，也不生成阶段二结果。会话结束后，宿主可明确选择继续 `process_request_body`，检查保留内容。追加越界与处理器错误独立；普通追加越界本身不设置 REQBODY_ERROR。现有无文件大小限制、处理器选择、解析、阶段规则及其干预仍在阶段处理时应用。访问器在后续阶段继续公开保留字节。

## 验证和剩余限制

`verification/gaps/REQUEST-BODY-CHUNK-APPEND-001/t2885/` 保存针对本地原版 v3.0.17 的 22 例实际成对运行，使用既有且未修改的原版公共 API 驱动及配置。记录追加返回值、保留长度、干预、阶段返回值、请求体/错误读回以及水果匹配控制。比较器包含已知答案与注入故障测试。集成回归覆盖三种动作、边界、已有前缀、后续可容纳块、二进制字节、空/缺失、生命周期错误、跨线程转移及延迟应用无文件限制。

本次只支持有限范围的普通字节追加，**不是增量处理器解析**，不支持文件/磁盘流式输入、响应体追加，也不宣称完整原版生命周期/API 等价。宿主缓冲内存与保留字节数成正比，限制零时无界。多个非空块需要复制，以满足现有连续借用阶段 API；尚未实现分散切片规则求值。分配耗尽/usize 溢出分支有检查，但引擎测试未注入此类故障。不宣称通用处理器/限制兼容性或 Gap 关闭；仍需独立审查与复现。

审查补充：`request_body_contracts::append_lifecycle::benign_append_native_paths_across_scoped_threads`
仅用空数据、二进制、普通水果文本及本地 Geo 夹具 IP，执行追加输入到
`@detectSQLi`、`@detectXSS` 和 `@geoLookup` 的路径。断言覆盖借用与合并输入、
恰好及超过限制、规则集共享、作用域线程中的会话/事务转移、后续阶段回读及存储复用。
这些普通检测阴性对照不是攻击检测准确率测试，也不代替独立 Safety 证据。
