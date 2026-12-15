# 保留的普通阶段 tag 原始字节

`RuleMessage::tags` 仍是面向显示的公开 `Vec<String>`，其顺序和重复值保持不变。普通第 1–5 阶段保留消息的 tag 展开原始字节可通过
`Transaction::message_tag_bytes(index)` 无损读取。索引对应消息出现顺序（与
`Transaction::messages()` 相同），而不是规则 ID。

返回的外层切片保持 tag 顺序及重复项。`Some(&[])` 表示该消息没有 tag；存在但展开为空的 tag 表示为一个空字节向量。缺失宏按引擎正常展开行为处理。`None` 表示索引无效或该消息不是受支持的普通第 1–5 阶段保留消息（例如 deny 记录）。第 0 阶段不会填充此访问器。访问器不会从显示字符串反向重建值。

```rust
use modsec::{Engine, Outcome, Request};
let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass,log,msg:'fruit',tag:'pear',tag:'pear'\"\n").unwrap();
let mut tx = rules.transaction(Request::new("GET"));
assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
assert_eq!(tx.message_tag_bytes(0), Some(&[b"pear".to_vec(), b"pear".to_vec()][..]));
```
