
### 增量干预配对

命名配对使用独立的 `paired-intervention.rules`：保留原 ID 6501 pass/log 规则，并在相同 POST 方法匹配上增加 ID 6502 deny/status:418。因此原有普通 pass/log 消费者及夹具保持不变；全新 GET 仍是无干预控制。两个公开 API 客户端均报告宿主可见的干预及状态码：Rust 来源于返回的 `Outcome::Deny`，原生侧来源于 `Transaction::intervention()`。状态码缺失表示不可用，与实测 `continue` 且无干预不同。运行上文相同的命名配对命令；输出解析分别保留断言、观测和原始流。KAT 要求 POST 状态为 418、GET 无状态码；定向消费者测试覆盖状态不匹配、数据缺失、预期状态错误及阶段观测交换。
