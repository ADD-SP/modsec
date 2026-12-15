# Body configuration readback

`RuleSet` exposes immutable effective request/response body configuration retained by the loader. Read it with `request_body_policy()`, `response_body_access()`, `response_body_limit()`, `request_body_json_depth_limit()`, and `xml_args_mode()`. Values reflect defaults and the last applicable declaration in ordered sources; they are not transaction-local processor selections and do not reparse configuration. Existing transaction accessors report per-request runtime state.

```rust
use modsec::{BodyAccess, Engine, XmlArgsMode};
let rules = Engine.load("SecRequestBodyLimit 4096\nSecResponseBodyAccess On\nSecParseXmlIntoArgs On\n")?;
assert_eq!(rules.request_body_policy().access, BodyAccess::On);
assert_eq!(rules.request_body_policy().limit, 4096);
assert!(rules.response_body_access());
assert_eq!(rules.xml_args_mode(), XmlArgsMode::On);
# Ok::<(), modsec::LoadError>(())
```
