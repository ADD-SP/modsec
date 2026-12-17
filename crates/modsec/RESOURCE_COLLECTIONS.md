# RESOURCE collection component

`collections::ResourceCollection` is an explicit safe-Rust API for binding a transaction to a literal, non-empty resource key and reading, replacing, or unsetting named byte members. Clones share the existing `CollectionStore`; separate instances are isolated. A ruleset transaction can bind this collection through `Transaction::bind_resource`; SecLang supports literal and ordinary transaction-macro `initcol:resource=KEY` binding on matched rules and `Transaction::resource_collection_key()` readback. Literal `setvar:RESOURCE.member=value` writes and `setvar:!RESOURCE.member` deletion are supported after a prior binding is retained; deletion removes the named member (case-insensitively) and a subsequent write can recreate it. A syntactically valid deletion is a no-op when no binding is active, including when the only binding is pending in the same action list. Unbound writes and malformed member names return execution errors. Literal empty assignment remains rejected; it is not a deletion form. Direct positive literal `RESOURCE:name` selectors read the selected shared-store member; dynamic selectors, member macros, and unbound selection remain unsupported. Host writes through `bind_resource` remain explicit. The native v3.0.17 design measurement and its limits are documented in `verification/gaps/T907-resource-native-evidence/README.md`; the paired compatibility gap is `verification/gaps/T907-RESOURCE-BINDING-001.md`. The component API rejects an explicitly empty key, but that is not the native behavior when `initcol` is omitted: native v3.0.17 accepts omitted binding and uses a persistent empty-key scope in the measured configuration. Do not equate those cases or claim complete compatibility. `collections::ResourceCollection` is an explicit safe-Rust API for binding a transaction to a literal, non-empty resource key and reading, replacing, or unsetting named byte members. Clones share the existing `CollectionStore`; separate instances are isolated. A ruleset transaction can bind this collection through `Transaction::bind_resource`; SecLang supports literal and ordinary transaction-macro `initcol:resource=KEY` binding on matched rules and `Transaction::resource_collection_key()` readback. Literal `setvar:RESOURCE.member=value` writes are supported after a prior binding is retained; ordinary value macro expansion uses transaction context. Unbound writes and malformed member assignments return execution errors. Direct positive literal `RESOURCE:name` selectors read the selected shared-store member; dynamic selectors, member macros, and unbound selection remain unsupported. Host writes through `bind_resource` remain explicit. For an already-bound literal member, SecLang `setvar:RESOURCE.member=+N` and `=-N` perform decimal-integer addition/subtraction and store the result as text; plain assignment continues to store its expanded text verbatim. Updates use the existing shared-store synchronization. See `verification/T2060-resource-arithmetic/` for bounded paired evidence and its limits. The native v3.0.17 design measurement and its limits are documented in `verification/gaps/T907-resource-native-evidence/README.md`; the paired compatibility gap is `verification/gaps/T907-RESOURCE-BINDING-001.md`. The component API rejects an explicitly empty key, but that is not the native behavior when `initcol` is omitted: native v3.0.17 accepts omitted binding and uses a persistent empty-key scope in the measured configuration. Do not equate those cases or claim complete compatibility.

Bindings expose typed `set_expiry_at(member, deadline)`, `set_expiry_after(member, now, ttl)`, and `get_at(member, now)`. Equality is expired and readback removes the entry; setting a deadline for an absent member creates an unreadable empty entry. This host API does not claim native compatibility.

```rust
use modsec::collections::ResourceCollection;
let resources = ResourceCollection::new();
let tx = resources.bind("fruit")?;
tx.set("color", b"red".as_slice())?;
assert_eq!(tx.get("color")?, Some(b"red".to_vec()));
let now = std::time::UNIX_EPOCH + std::time::Duration::from_secs(10);
tx.set_expiry_after("color", now, std::time::Duration::from_secs(5))?;
assert_eq!(tx.get_at("color", now + std::time::Duration::from_secs(5))?, None);
# Ok::<(), Box<dyn std::error::Error>>(())
```

# RESOURCE 集合组件

`collections::ResourceCollection` 提供显式、安全的 Rust API：将事务绑定到非空字面资源键，并读取、替换或取消设置命名字节成员。克隆实例共享现有 `CollectionStore`；独立实例相互隔离。规则集事务可通过 `Transaction::bind_resource` 绑定该集合；SecLang 已支持匹配规则上的字面量及普通事务宏 `initcol:resource=KEY` 绑定及 `Transaction::resource_collection_key()` 读取。宏值在匹配动作执行时按当前事务状态展开；不支持的宏会返回执行错误。成员写入、选择器及 RESOURCE 规则变量求值仍不支持。对于已绑定的字面成员，SecLang `setvar:RESOURCE.member=+N` 和 `=-N` 执行十进制整数加减，并以文本形式保存结果；普通赋值仍按原样保存展开后的文本。更新使用现有共享存储同步机制。有限范围的配对证据及其局限见 `verification/T2060-resource-arithmetic/`。原生 v3.0.17 测量及其局限见 `verification/gaps/T907-resource-native-evidence/README.md`；配对兼容性差距见 `verification/gaps/T907-RESOURCE-BINDING-001.md`。组件 API 拒绝显式空键，但这不等于省略 `initcol` 时的原生行为：测得的 v3.0.17 配置接受省略绑定，并使用持久的空键作用域。不得混淆两者或声称端到端兼容。

`RuleSet::with_resource_state` 的可运行 Rustdoc 示例演示独立加载间的共享。它为返回的不可变规则集选择存储，不会修改或重定向已有规则集或事务。

绑定提供类型化的 `set_expiry_at(member, deadline)`、`set_expiry_after(member, now, ttl)` 和 `get_at(member, now)`。到达截止时刻即视为过期，读回会删除条目；对缺失成员设置截止时刻会创建不可读的空条目。此宿主 API 不声称与原生实现兼容。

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

Bindings from transactions created by clones of one ruleset share state. Independently loaded rulesets remain isolated by default; explicitly opt in to cross-load sharing with `RuleSet::with_resource_state(&resources)`, passing clones of the same host-owned `ResourceCollection` to each ruleset. This redirects only typed RESOURCE state, not GLOBAL, IP, or legacy collection state. Existing rulesets and transactions retain their original selected handle. SecLang literal `initcol:resource=KEY` binds only after a rule matches; the transaction exposes the selected key through `resource_collection_key()`. RESOURCE member actions, selectors, macros, and value evaluation are not implemented.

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

同一规则集克隆产生的事务绑定共享状态。独立加载的规则集默认相互隔离；如需跨加载共享，可将同一宿主拥有的 `ResourceCollection` 克隆传给各规则集的 `RuleSet::with_resource_state(&resources)` 显式启用。此选择仅重定向类型化 RESOURCE 状态，不影响 GLOBAL、IP 或旧式集合状态。现有规则集及事务保留原先选择的句柄。SecLang 字面量 `initcol:resource=KEY` 仅在规则匹配后绑定；事务通过 `resource_collection_key()` 暴露所选键。此前绑定保留后支持字面量 `setvar:RESOURCE.member=value` 写入及 `setvar:!RESOURCE.member` 删除；删除按不区分大小写的成员名移除成员，后续可重新写入。若没有活动绑定（包括同一动作列表中仅有待提交的绑定），语法有效的删除是空操作；未绑定写入及格式错误成员名仍返回执行错误。字面量空值赋值仍被拒绝，不能视为删除。RESOURCE 选择器及成员宏仍不支持。
