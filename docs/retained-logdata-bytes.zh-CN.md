# 保留 logdata 的原始字节

`Transaction::message_logdata_bytes(index)` 可无损读取各阶段已保留的普通规则
消息的展开后 `logdata`。索引与 `messages()` 中从零开始的索引一致。若消息路径
暂不支持、索引无效或规则没有 `logdata`，返回 `None`；支持的展开结果为空时返回
`Some(&[])`。现有 `RuleMessage::logdata` 仍是面向显示的 UTF-8 字符串，公开
`RuleMessage` 布局保持不变。本访问器不改变 observer 回调，也不通过回调暴露字节。
本增量不覆盖干预消息及特殊消息路径。最终审计事实视图会在选择 H 段时公开同一组
按出现顺序保留的字节值，包括后续阶段的消息；该视图不会重新展开或重建这些值。

使用匹配的 v3.0.17 公开夹具核对保留字节：阶段 1 POST 规则使用
`msg:'fruit label'` 和 `logdata:'%{REQUEST_HEADERS.X-Fruit}'`。原生
`RuleMessage::m_data` 对 Latin-1 `pêche` 返回 `70 ea 63 68 65`，对 UTF-8
`pêche` 返回 `70 c3 aa 63 68 65`；缺失和空请求头均保留空字节串，新建的不匹配
GET 事务不保留消息。Rust 回归使用相同规则和请求头输入，断言精确字节、显示行为、
空值与缺失值以及新事务的不匹配行为。这是针对性夹具比较，不代表一般兼容性结论。
