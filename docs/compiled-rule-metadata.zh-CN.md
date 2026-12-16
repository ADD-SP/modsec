# 编译后规则描述元数据

`RuleSet::rule_label(id)` 可在事务创建前读取最终规则集中的不可变描述元数据。它返回借用的 `RuleLabelLookup`；`RuleLabel.severity` 表示规则自身的声明，`effective_severity` 与 `severity_origin` 则表示解析后的有效严重级别，以及其来源为显式声明、缺失或继承自该规则阶段的默认动作。准确度和成熟度仍分别保留为可选数值声明。即使 `SecDefaultAction` 在规则之后声明，也会在读取前完成解析。求值热路径不会因此复制这些元数据。

```rust
use modsec::{Engine, RuleLabelLookup, RuleSeverityOrigin, Severity};

let rules = Engine.load(concat!(
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:93001,phase:1,pass,severity:4,accuracy:'8',maturity:'7'\"\n",
    "SecDefaultAction \"phase:1,pass,severity:2\"\n",
)).expect("有效规则文本");
let RuleLabelLookup::Rule(label) = rules.rule_label(93001) else { panic!("未找到规则") };
assert_eq!(label.severity, Some(&Severity::Numeric(4)));
assert_eq!(label.effective_severity, Some(&Severity::Numeric(4)));
assert_eq!(label.severity_origin, RuleSeverityOrigin::Explicit);
assert_eq!((label.accuracy, label.maturity), (Some(8), Some(7)));
```

这是 Rust 独有的事务前读取 API，不代表与原生 API 行为一致。原生定向对照及发现的一处“空字符串与缺失值”保留消息/日志数据差异，记录于 [`verification/gaps/COMPILED-RULE-METADATA-001.md`](../verification/gaps/COMPILED-RULE-METADATA-001.md)。可用 `cargo test -p modsec --test compiled_metadata_native_fixtures --locked` 重现 Rust 对照。原生源代码、夹具、输出和命令位于 `verification/native/compiled-rule-metadata/`。
