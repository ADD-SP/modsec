# Bounded audit text serialization

`Transaction::serialize_audit_text` is an opt-in, synchronous, in-memory partial serializer. It requires finalized eligible logging. It emits A/Z framing plus selected B and F sections when finalized facts are available. B carries method, URI, protocol and ordered request headers; F carries response protocol, numeric status and ordered response headers. Missing required facts return typed `MissingSectionFacts`; parts outside A/B/F/Z return `UnsupportedSection`. No selected information is silently dropped. Invalid framing input returns `InvalidContext`. Ineligible or unfinished transactions return `Ok(None)`.

This is not a complete ModSecurity v3 serial record: it does not synthesize client/server addresses, ports, host, raw request lines, or other unavailable values. No file/network activity or sink routing occurs. The timestamp's shape is checked, but its calendar validity and provenance are the host's responsibility. The bounded coverage is limited to observed A/B/F/Z behavior; this is not a claim of full-format compatibility.

## 双语说明

`Transaction::serialize_audit_text` 是可选、同步、仅内存的部分序列化器；仅在日志阶段完成且审计符合条件后生成。当前支持 A/Z，以及事实可用时选中的 B/F（B 包含方法、URI、协议和有序请求头；F 包含响应协议、数字状态和有序响应头）。必需事实缺失返回类型化 `MissingSectionFacts`；A/B/F/Z 之外返回 `UnsupportedSection`，不会静默丢弃所选信息；无效帧参数返回 `InvalidContext`。尚未完成或不符合条件的事务返回 `Ok(None)`。

这不是完整的 ModSecurity v3 串行审计记录：不会伪造客户端/服务器地址、端口、主机、原始请求行或其他缺失事实。不会访问文件或网络，也不会路由到 sink。时间戳只校验格式，日历有效性及来源由宿主负责。目前仅实现已观测到的 A/B/F/Z 有界行为，不代表完整格式兼容。

`Transaction::deliver_audit_text` is the explicit synchronous delivery companion: it serializes first, then calls only the supplied `AuditSink` with the configured destination metadata. It never opens that path. Serialization errors and sink errors are distinct (`Result<Option<Result<(), S::Error>>, AuditTextError>`). Hosts may retry sink failures, but retries are not deduplicated and may duplicate a record if a sink committed before returning an error. A configured non-Serial destination yields no delivery.

`Transaction::deliver_audit_text` 是显式同步交付接口：先序列化，再仅向调用方提供的 `AuditSink` 传入配置的目的地元数据；引擎不会打开该路径。序列化错误与 sink 错误分别报告（`Result<Option<Result<(), S::Error>>, AuditTextError>`）。宿主可以重试 sink 失败，但接口不去重；若 sink 已提交后才报错，重试可能产生重复记录。配置的目的地非 Serial 时不交付。

## Host delivery example

The sink owns the destination policy; the engine passes the configured destination as metadata and never opens it. For example, a host can collect records in memory:

```rust
use modsec::{AuditDestination, AuditSink, Engine, Request};
struct MemorySink(Vec<Vec<u8>>);
impl AuditSink for MemorySink {
    type Error = std::convert::Infallible;
    fn write_record(&mut self, _destination: &AuditDestination, bytes: &[u8]) -> Result<(), Self::Error> {
        self.0.push(bytes.to_vec());
        Ok(())
    }
}
let engine = Engine::new()?;
let rules = engine.load_rules("SecRuleEngine On\\nSecAuditEngine RelevantOnly\\nSecAuditLogType Serial\\nSecAuditLog /host/selected/path\\nSecRule REQUEST_METHOD \\\"@streq POST\\\" \\\"id:991001,phase:1,deny,log\\\"")?;
let mut tx = rules.transaction(Request::new("POST", "/fruit", "HTTP/1.1"));
tx.process_request_headers()?;
tx.process_request_body()?;
tx.process_response_headers()?;
tx.process_response_body()?;
tx.process_logging()?;
let mut sink = MemorySink(Vec::new());
let delivered = tx.deliver_audit_text(
    modsec::AuditTextContext { action_id: "host-id", boundary: "host-boundary", timestamp: "20261217-120000" },
    &mut sink,
)?;
assert!(delivered.is_some());
# Ok::<(), Box<dyn std::error::Error>>(())
```

The path above is deliberately inert metadata: this example's sink stores bytes only in memory. Hosts must define durability, atomicity, and retry/idempotency policy; a retry after an ambiguous sink failure can duplicate output. The serialized record remains a limited A/Z envelope, not a complete native record.

宿主交付示例：sink 自行决定目的地策略；引擎仅将配置目的地作为元数据传递，绝不会打开路径。上例的 sink 仅将记录保存在内存中。宿主须自行定义持久性、原子性及重试/幂等策略；sink 失败状态不明确时重试可能产生重复输出。该记录仍是有限的 A/Z 信封，并非完整原生记录。

## Effective identity-bound A/Z

`serialize_audit_serial` is a second opt-in path. It takes the effective transaction identity from the transaction (an explicitly supplied unique ID, or the transaction-owned ID prepared by `transaction_with_correlation`) rather than accepting a second ID that could disagree. A plain transaction with no identity returns `MissingTransactionIdentity`; this never invents identity. Repeated serialization retains the same identity, while separate transactions keep separate labels. `AuditSerialContext` requires the host to provide a timestamp, UTC offset and `AuditTimeProvenance`; this API does not sample a clock or infer timezone. The caller supplies the local civil timestamp as `DD/Mon/YYYY:HH:MM:SS`; the offset is rendered as `+HHMM`/`-HHMM` adjacent to it. A/Z framing uses `---boundary---A--`, brackets around the timestamp/offset field, and a trailing blank line after Z. With no selected header section A is followed by a blank line; when B/F follows A, its marker follows A's terminating LF directly. Selected B/F sections use `---boundary---B--` / `F--` framing, preserve finalized section and ordinary header order, and have a blank line after payload. A final B payload has the observed additional LF before Z; a final F payload does not. Missing required facts and unsupported parts fail explicitly. Output is bytes only and does not change sink/path behavior.

`serialize_audit_serial` 是另一个显式可选接口。它从事务读取有效身份（显式提供的 unique ID，或由 `transaction_with_correlation` 为事务生成的身份），不再接受可能与事务不一致的第二个 ID。普通事务缺少身份时返回 `MissingTransactionIdentity`，不会擅自生成身份。重复序列化保留相同身份，不同事务使用不同标签。`AuditSerialContext` 要求宿主提供时间戳、UTC 偏移及 `AuditTimeProvenance`；接口不采样时钟或推断时区。宿主以 `DD/Mon/YYYY:HH:MM:SS` 提供本地时间；偏移以 `+HHMM`/`-HHMM` 紧随其后。A/Z 使用 `---boundary---A--`，并在 Z 后保留尾随空行。若未选择头部段，A 后为空行；若 B/F 紧随 A，段标记直接接在 A 的结束换行后。选中的 B/F 使用 `---boundary---B--` / `F--` 分帧，保留 finalized section 顺序及普通头部顺序，payload 后为空行。最终段为 B 时，Z 前另有观测到的一个 LF；最终段为 F 时没有。必需事实缺失和不支持的部分均显式报错。该接口仅返回字节，不更改 sink 或路径行为。

## Bounded JSON body selection

`Transaction::serialize_audit_json` supports the selected C/E request and response body members within its existing bounded JSON envelope. Selected body members are represented even when no body was attached (as an empty string); unselected members are omitted. Request-body CR/LF is represented with visible `\\x0d` / `\\x0a` escapes as observed in v3.0.17, while response-body line breaks use JSON escaping. Bodies must be valid UTF-8 for this string-based projection; invalid bytes return `InvalidContext`. Unsupported selected sections remain typed errors. This serializer remains memory-only and does not claim support for other JSON sections or routing.

## 有界 JSON 正文选择

`Transaction::serialize_audit_json` 在现有有界 JSON 信封中支持所选 C/E 请求和响应正文。所选正文成员即使未附加正文也会表示为空字符串；未选择的成员省略。按 v3.0.17 实测，请求正文 CR/LF 使用可见的 `\\x0d` / `\\x0a` 转义，响应正文换行使用 JSON 转义。该字符串投影要求正文为有效 UTF-8；无效字节返回 `InvalidContext`。其他不支持的所选段仍返回类型化错误。此序列化器仍仅在内存中工作，不声称支持其他 JSON 段或路由。
