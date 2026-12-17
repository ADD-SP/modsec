# 保留的普通第一阶段消息字节

`Transaction::message_text_bytes(index)` 按 `Transaction::messages()` 的相同出现顺序，返回受支持的、保留的普通第一阶段 `msg` 展开后原始字节。`None` 表示该位置没有受支持的保留消息字节（也包括无效索引）；空切片表示保留值为空。此接口与 `RuleMessage::message` 分离，后者仍是 UTF-8 有损显示形式。此接口不改写回调输入、字面量 `RuleMessage` 构造、日志序列化或后续阶段行为。

回归 `crates/modsec/tests/message_logging/rule_messages.rs::retained_message_bytes_match_shared_native_phase_one_fixtures` 重用 `verification/gaps/T-1224/` 中归档的完全相同二进制输入和规则。覆盖普通匹配的 GET/第一阶段 pass/log 规则、Latin-1 `café`（`63 61 66 e9`）、UTF-8 `café`（`63 61 66 c3 a9`）、ASCII、空值与省略的请求头，以及全新事务中的不匹配。两种匹配的重音情况中，原生公开 `m_message` 和 Rust `message_text_bytes(0)` 均保留相应输入字节；第二条字面消息是 ASCII `literal peach`。两端的空头与缺失头在这些规则下均展开为空字节；公开展开消息无法区分二者来源。两种全新事务不匹配情况均不保留消息。

原生归档记录了 v3.0.17 公开观测、确切调用、环境和范围限制。配对 Rust 断言使用相同夹具文件。该有限结果不证明标签字节、回调、链规则、最终事实、序列化或后续阶段的兼容性。标签出现顺序不属于本次 API 增量。
