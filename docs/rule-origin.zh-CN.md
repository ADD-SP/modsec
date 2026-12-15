# 规则声明来源

`RuleSet::rule_origin(id)` 返回成功编译的、显式编号的普通 `SecRule` 声明所在的规范化文件路径和从 1 开始的物理行号。该查询只读，已编译规则集保持不可变并满足 `Send + Sync`。

```rust
use modsec::Engine;

let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7,phase:1,pass\"")?;
assert_eq!(rules.rule_origin(7), None); // 内存输入没有文件系统来源。
# Ok::<(), Box<dyn std::error::Error>>(())
```

从文件加载的规则保留其真实声明来源，包括被包含的文件。未知 ID 和没有文件来源的规则返回 `None`；此 API 不会通过扫描规则文本推测位置。
