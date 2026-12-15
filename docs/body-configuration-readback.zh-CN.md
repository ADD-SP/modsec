# 请求与响应正文配置读取

`RuleSet` 提供加载器保留的不可变、有效请求/响应正文配置。可调用 `request_body_policy()`、`response_body_access()`、`response_body_limit()`、`request_body_json_depth_limit()` 和 `xml_args_mode()`。返回值包含默认值，并遵循有序配置源中最后生效的声明；它们不是事务级处理器选择，也不会重新解析配置。现有事务访问器用于读取每个请求的运行时状态。

```rust
use modsec::{BodyAccess, Engine, XmlArgsMode};
let rules = Engine.load("SecRequestBodyLimit 4096\nSecResponseBodyAccess On\nSecParseXmlIntoArgs On\n")?;
assert_eq!(rules.request_body_policy().access, BodyAccess::On);
assert_eq!(rules.request_body_policy().limit, 4096);
assert!(rules.response_body_access());
assert_eq!(rules.xml_args_mode(), XmlArgsMode::On);
# Ok::<(), modsec::LoadError>(())
```
