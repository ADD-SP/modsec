# CRS-RETAINED-BYTES-001：遗漏原生保留消息字节

- 类别/状态：验证工具遗漏；本次已处理，仅有合成 KAT。
- 范围：`verification/crs_offline/producer_conversion.py` 当前原生 transcript 转换。
- 发现版本：任务起始版本 `7cf513779aa0f69e68bce2c905dc38de915cdd48`。
- 现象：RETAIN 记录携带消息十六进制字节、事务身份、规则 ID 和阶段，但转换结果只暴露 ID 投影，消费者无法检查提供的保留消息字节。
- 修改：转换现按序暴露 `stored_messages`，保留 `actual_ordered_ids` 及其仅按 ID 判断的行为。回调日志仍为独立字段。此验证的是记录格式/关联，不证明来源真实性，也不推断回调与存储消息等价。
- 证据：`PYTHONPATH=verification/crs_offline python -m unittest test_producer_conversion`（合成 fruit 标签单元测试；未执行夹具、语料或 producer）。
- 限制：未使用真实 native transcript 或夹具；不声称引擎兼容。此处未确认 Rust 源码细节，也未确认消息字节是否可能不可用。
