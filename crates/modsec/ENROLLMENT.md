# Enrollment extent / 编译规则登记范围

`RuleSet::enrolled_rules()` returns borrowed, read-only metadata for retained executable top-level groups, in compiled source order. `member_count` is the number of source statements in that completed group, including its starter; standalone rules and actions have count one. It is structural metadata, not a count of matches, actions, or runtime executions. The immutable compiled representation is inspected directly: no configuration is reparsed and no member text or rule internals are exposed. Chains rejected as incomplete are never returned. Existing grouping, ID and phase semantics are unchanged.

`RuleSet::enrolled_rules()` 按编译后的源顺序返回保留的可执行顶层组的只读元数据。`member_count` 是完整组中的源语句数，包含链起始语句；普通独立规则和动作的值为一。它只表示结构，不表示匹配、动作或运行次数。接口直接读取不可变编译结果，不重新解析配置，也不暴露成员文本或规则内部信息。未完成而被拒绝的链不会出现在结果中。原有分组、ID 和 phase 语义保持不变。

```rust
use modsec::Engine;
let rules = Engine.load(r#"SecRule REQUEST_METHOD "@streq GET" "id:7,phase:1,pass,nolog,chain"
SecRule REQUEST_METHOD "@streq GET" "nolog""#)?;
let groups: Vec<_> = rules.enrolled_rules().collect();
assert_eq!(groups[0].member_count, 2);
# Ok::<(), Box<dyn std::error::Error>>(())
```
