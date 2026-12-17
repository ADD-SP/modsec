# Enrollment extent / 编译规则登记范围

`RuleSet::enrolled_rules()` returns borrowed, read-only metadata for retained executable top-level groups, in compiled source order. `member_count` is the number of source statements in that completed group, including its starter; standalone rules and actions have count one. It is structural metadata, not a count of matches, actions, or runtime executions. The immutable compiled representation is inspected directly: no configuration is reparsed and no member text or rule internals are exposed. Chains rejected as incomplete are never returned. Existing grouping, ID and phase semantics are unchanged.

`RuleSet::enrolled_declarations()` joins each retained ordinary group with its own final static label and physical declaration origin. The origin is the chain starter's location, while the final label may include inherited/aggregated chain metadata. Entries follow compiled enrollment order. In-memory inputs and unavailable source maps have no origin. Continuation members are not separate entries, and this API does not provide source-read receipt identities. Existing ID-based `rule_label` and `rule_origin` behavior is unchanged.

`RuleSet::enrolled_rules()` 按编译后的源顺序返回保留的可执行顶层组的只读元数据。`member_count` 是完整组中的源语句数，包含链起始语句；普通独立规则和动作的值为一。它只表示结构，不表示匹配、动作或运行次数。接口直接读取不可变编译结果，不重新解析配置，也不暴露成员文本或规则内部信息。未完成而被拒绝的链不会出现在结果中。原有分组、ID 和 phase 语义保持不变。

`RuleSet::enrolled_declarations()` 将每个保留的普通顶层组与其自身的最终静态标签和物理声明来源关联。链组来源是起始语句位置；最终标签可能包含继承或聚合的链元数据。条目顺序为编译登记顺序。内存文本或不可用的来源映射不提供来源位置。链续接成员不会单独成为条目；此 API 不提供来源读取回执身份。现有基于 ID 的 `rule_label` 和 `rule_origin` 行为不变。

```rust
use modsec::Engine;
let rules = Engine.load(r#"SecRule REQUEST_METHOD "@streq GET" "id:7,phase:1,pass,nolog,chain"
SecRule REQUEST_METHOD "@streq GET" "nolog""#)?;
let groups: Vec<_> = rules.enrolled_rules().collect();
assert_eq!(groups[0].member_count, 2);
# Ok::<(), Box<dyn std::error::Error>>(())
```
