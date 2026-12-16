# 同步提交响应体

`Transaction::submit_response_body` 是新增的完整响应体 API，供宿主在提供响应体时立即取得大小限制决定；调用须位于响应头阶段之后、第 4 阶段之前。该方法返回 `ResponseBodySubmission`。`intervention_status: Some(code)` 表示引擎请求宿主使用该状态码，不代表响应已经具有此状态，也不表示第 4 阶段已经运行。宿主可立即观察干预结果，并决定是否继续驱动事务。

此方法同步应用响应体访问、MIME 选择和已配置的响应体限制。符合检查条件且超限时，`Reject` 请求 403 并保留空的引擎视图；`ProcessPartial` 不产生干预，只保留允许的前缀。不符合 MIME 选择条件的响应体在提交时不会保留，也不会请求干预。具体适用范围由配置的 MIME 列表决定。这不是流式接口：方法只接收一个完整的借用切片。

实测发现，`SecResponseBodyMimeTypesClear` 后又显式添加 MIME 条目的配置有不同表现：配对原生控制中，两种媒体类型的限额内 body 均保留，超限 body 均被拒绝；跳过第 4 阶段规则，但仍运行第 5 阶段。本接口保留了这一有限观测。该控制不用于比较选中/未选中的媒体，也不据此推断其他 clear-list 配置。

`Transaction::response_body()` 仍返回宿主提供的原始字节；`retained_response_body()` 返回提交后（或后续第 4 阶段求值后）引擎保留的视图。源切片不会被修改。提交本身不执行规则；调用 `process_response_body()` 才会运行第 4 阶段。对于已选中但被拒绝的响应体，第 4 阶段仍针对空的保留视图运行，因此即使提交时已返回干预请求，无条件第 4 阶段规则仍可能执行。第 4 阶段返回值与宿主实际响应状态是不同的观测。

旧版 `attach_response_body` 仍是纯借用附加接口，保留原有的第 4 阶段限制处理行为。单个事务不要同时使用两种方法。两者均只能使用一次；提交接口必须在成功处理响应头后调用。无效顺序或重复提供响应体时返回 `ResponseAttachmentError`。

已知后续差异：对于配对配置中的 P5 `logdata:%{RESPONSE_BODY}` 动作，若提交媒体不符合选择条件，第 4 阶段没有响应体视图，Rust 当前会返回 `State(InvalidMacro("RESPONSE_BODY"))`。旧 API 也存在此不可用响应体宏行为；本接口不会将其静默转换成成功阶段结果。原生对照及具体输入见 §5.5 证据。

```rust
use modsec::{Engine, Header, Outcome, Request};

let rules = Engine.load(concat!(
    "SecRuleEngine On\n",
    "SecResponseBodyAccess On\n",
    "SecResponseBodyMimeType text/plain\n",
    "SecResponseBodyLimit 5\n",
    "SecResponseBodyLimitAction Reject\n",
))?;
let headers = [Header { name: b"Content-Type", value: b"text/plain" }];
let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
assert_eq!(tx.process_response_headers()?, Outcome::Continue);
let body = *b"banana";
let result = tx.submit_response_body(&body)?;
assert_eq!(result.intervention_status, Some(403));
assert_eq!(tx.response_body(), Some(&body[..]));
assert_eq!(tx.retained_response_body(), Some(&b""[..]));
assert_eq!(tx.process_response_body()?, Outcome::Continue);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## 实测边界

`verification/probes/paired-media/T-1342-native/` 保存了隔离配对证据：原版 v3.0.17 的追加接口，与 Rust 旧附加/阶段接口及新增提交接口。实验使用相同物理规则配置和字节输入、选中的 `text/plain`、明确未选中的 `application/octet-stream`、独立新事务，以及五字节上限下的 4/5/6 字节输入。证据记录原生返回码、保留视图、立即干预轮询、阶段标记和延迟轮询控制。此证据由参与设计的成员测得，Rust 结果由实现者自测；两者均非独立验证。配对报告记录哈希、命令、原始输出和限制。该实验不能证明流式处理、其他媒体类型或所有配置的行为。
