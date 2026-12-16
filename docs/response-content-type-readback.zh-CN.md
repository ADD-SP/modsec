# `RESPONSE_CONTENT_TYPE` 宿主读回

`Transaction::readback(b"RESPONSE_CONTENT_TYPE")` 在尚未附加响应头时返回 `None`。附加后返回一个标量 `VariableValue`（`key: None`），借用最后一个大小写不敏感匹配的 `Content-Type` 字段中的有效 token。token 是第一个分号前的字节，不会裁剪空白。已附加但没有 Content-Type 或其值为空时，返回含一个空借用值的 `Some`。这是仅供宿主观察的读取，不执行阶段，也不改变规则可见性。包括带冒号后缀在内的其他形式仍返回类型化的 `UnsupportedSelector` 错误。现有 `RESPONSE_HEADERS` selector 不变。

## 测量与边界

`crates/modsec/tests/response_content_type_readback.rs` 中的 Rust 测试测量重复字段（最后一个生效）、类似 `text/plain` 的普通参数剥离、水果标签、无响应头来源与已附加空来源、空 Content-Type 及 token 首尾空白，并断言借用及精确字节。既有 native phase-3 公共客户端证据见 `verification/gaps/RESPONSE-CONTENT-TYPE-PHASE3-NATIVE.md` 及其 `.cpp`、`.out`：它通过 native 规则测量合成 text/fruit 媒体类型和带参数形式，并非等价的宿主读回 API。`RESPONSE-CONTENT-TYPE-WS-001.md` 记录此前配对空白测量。两组独立观测不表示宿主 API 相同，也不将 native 结论扩展到重复/空字段的宿主读回。

运行：`cargo test --locked -p modsec --test response_content_type_readback`。
