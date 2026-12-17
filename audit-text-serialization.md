# Bounded audit text serialization

`Transaction::serialize_audit_text` is an opt-in, synchronous, in-memory partial serializer. It requires finalized eligible logging. The initial contract emits only A/Z framing with caller-supplied timestamp, transaction identifier, and boundary. The selected parts are checked: a selected part other than A or Z yields `AuditTextError::UnsupportedSection`; no selected information is silently dropped. Invalid framing input returns `InvalidContext`. Ineligible or unfinished transactions return `Ok(None)`.

This is not a complete ModSecurity v3 serial record: it does not synthesize client/server addresses, ports, host, raw request lines, or other unavailable values. No file/network activity or sink routing occurs. The timestamp's shape is checked, but its calendar validity and provenance are the host's responsibility. The serialized A payload currently consists of timestamp and supplied transaction ID; this is an explicitly limited native-shaped increment, not a claim of full-format compatibility.

## 双语说明

`Transaction::serialize_audit_text` 是可选、同步、仅内存的部分序列化器；仅在日志阶段完成且审计符合条件后生成。当前仅支持 A/Z 分帧，并要求调用方提供时间戳、事务标识和边界字符串。若配置选择了 A/Z 以外的部分，将返回 `AuditTextError::UnsupportedSection`，不会静默丢弃所选信息；无效帧参数返回 `InvalidContext`。尚未完成或不符合条件的事务返回 `Ok(None)`。

这不是完整的 ModSecurity v3 串行审计记录：不会伪造客户端/服务器地址、端口、主机、原始请求行或其他缺失事实。不会访问文件或网络，也不会路由到 sink。时间戳只校验格式，日历有效性及来源由宿主负责。当前 A 部分仅包含时间戳和调用方提供的事务标识；这是有限的类原生格式增量，不代表完整格式兼容。

`Transaction::deliver_audit_text` is the explicit synchronous delivery companion: it serializes first, then calls only the supplied `AuditSink` with the configured destination metadata. It never opens that path. Serialization errors and sink errors are distinct (`Result<Option<Result<(), S::Error>>, AuditTextError>`). Hosts may retry sink failures, but retries are not deduplicated and may duplicate a record if a sink committed before returning an error. A configured non-Serial destination yields no delivery.

`Transaction::deliver_audit_text` 是显式同步交付接口：先序列化，再仅向调用方提供的 `AuditSink` 传入配置的目的地元数据；引擎不会打开该路径。序列化错误与 sink 错误分别报告（`Result<Option<Result<(), S::Error>>, AuditTextError>`）。宿主可以重试 sink 失败，但接口不去重；若 sink 已提交后才报错，重试可能产生重复记录。配置的目的地非 Serial 时不交付。
