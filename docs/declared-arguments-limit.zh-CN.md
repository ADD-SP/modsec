# 已声明的参数数量上限

`RuleSet::declared_arguments_limit()` 返回最后一次显式配置的 `SecArgumentsLimit`；省略该指令时返回 `None`。这与 `arguments_limit()` 不同：后者仍返回生效上限（省略时目前为 1000）。重复声明仍遵循原有的“最后一项生效”行为。已声明值仅为配置元数据，不改变解析或事务行为。

```rust
use modsec::Engine;
let rules = Engine.load("SecArgumentsLimit 2\n")?;
assert_eq!(rules.declared_arguments_limit(), Some(2));
assert_eq!(rules.arguments_limit(), 2);
# Ok::<(), modsec::LoadError>(())
```
