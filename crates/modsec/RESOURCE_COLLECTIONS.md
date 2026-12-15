# RESOURCE collection component

`collections::ResourceCollection` is an explicit safe-Rust API for binding a transaction to a literal, non-empty resource key and reading, replacing, or unsetting named byte members. Clones share the existing `CollectionStore`; separate instances are isolated. A ruleset transaction can bind this collection through `Transaction::bind_resource`; SecLang `initcol`, selectors, macros, compiler, and evaluator integration remain separate and unverified for RESOURCE. The native v3.0.17 design measurement and its limits are documented in `verification/gaps/T907-resource-native-evidence/README.md`; the paired compatibility gap is `verification/gaps/T907-RESOURCE-BINDING-001.md`. The component API rejects an explicitly empty key, but that is not the native behavior when `initcol` is omitted: native v3.0.17 accepts omitted binding and uses a persistent empty-key scope in the measured configuration. Do not equate those cases or claim end-to-end compatibility.

```rust
use modsec::collections::ResourceCollection;
let resources = ResourceCollection::new();
let tx = resources.bind("fruit")?;
tx.set("color", b"red".as_slice())?;
assert_eq!(tx.get("color")?, Some(b"red".to_vec()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

# RESOURCE 集合组件

`collections::ResourceCollection` 提供显式、安全的 Rust API：将事务绑定到非空字面资源键，并读取、替换或取消设置命名字节成员。克隆实例共享现有 `CollectionStore`；独立实例相互隔离。规则集事务可通过 `Transaction::bind_resource` 绑定该集合；SecLang `initcol`、选择器、宏、编译器和求值器集成仍属独立范围，RESOURCE 的这些行为尚未验证。原生 v3.0.17 测量及其局限见 `verification/gaps/T907-resource-native-evidence/README.md`；配对兼容性差距见 `verification/gaps/T907-RESOURCE-BINDING-001.md`。组件 API 拒绝显式空键，但这不等于省略 `initcol` 时的原生行为：测得的 v3.0.17 配置接受省略绑定，并使用持久的空键作用域。不得混淆两者或声称端到端兼容。

## Host transaction binding

A host can bind an ordinary key from a transaction, with the transaction's ruleset store as backing:

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On\n")?;
let tx = rules.transaction(Request::new("GET"));
let resource = tx.bind_resource("fruit")?;
resource.set("color", b"red".as_slice())?;
assert_eq!(resource.get("color")?, Some(b"red".to_vec()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Bindings from transactions created by clones of one ruleset share state. Separately loaded rulesets and distinct resource keys are isolated. This exposes host lifecycle access only; SecLang `initcol`, rule actions, selectors, macros, and evaluator behavior remain out of scope and are not claimed compatible.

## 宿主事务绑定

宿主可从事务绑定普通键，并使用该事务所属规则集的共享存储：

```rust
use modsec::{Engine, Request};
let rules = Engine.load("SecRuleEngine On\n")?;
let tx = rules.transaction(Request::new("GET"));
let resource = tx.bind_resource("fruit")?;
resource.set("color", b"red".as_slice())?;
assert_eq!(resource.get("color")?, Some(b"red".to_vec()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

同一规则集克隆产生的事务绑定共享状态。独立加载的规则集及不同资源键彼此隔离。本接口仅提供宿主生命周期访问；SecLang `initcol`、规则动作、选择器、宏和求值行为不在范围内，也不宣称兼容。
