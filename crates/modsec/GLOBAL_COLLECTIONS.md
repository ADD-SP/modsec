# GLOBAL collection component

`collections::GlobalCollection` is the explicit in-memory owner for GLOBAL
variables. Keep one instance with the host/application and clone it only when
you intend to share the namespace. Call `bind()` for each transaction; the
result is a transaction-local handle, while individual `get`, `create`,
`update`, `set`, and `delete` operations affect the shared namespace. Values
are bytes and names are exact, case-sensitive keys.

```rust
use modsec::collections::GlobalCollection;

let global = GlobalCollection::new();
let transaction = global.bind();
transaction.create("counter", b"1".as_slice())?;
assert_eq!(transaction.get("counter")?, Some(b"1".to_vec()));
# Ok::<(), modsec::collections::CollectionError>(())
```

`RuleSet::with_global_state(&state)` opts an immutable ruleset into this
namespace before creating transactions. This enables ordinary SecLang
`GLOBAL` readers and writers to share state across independently loaded
rulesets. A transaction keeps the binding selected by its ruleset at creation;
new independent `Engine::load` calls remain isolated unless explicitly bound.
Host reads/writes and rule actions see the same ordinary values. The separate
generic `CollectionStore` returned by `RuleSet::collections()` stores keyed
collection data for other collection APIs; its `Collection::Global` enum
variant is not the rule-visible `GLOBAL` root and is not implicitly coupled.
Both APIs use explicit in-memory owners, with synchronized individual
operations, no additional global singleton or expiry behavior.

# GLOBAL 集合组件

`collections::GlobalCollection` 是 GLOBAL 变量的显式内存所有者。由宿主/应用
保存一个实例；仅在需要共享命名空间时克隆它。每个事务调用 `bind()`，得到事务
本地句柄；各个 `get`、`create`、`update`、`set` 和 `delete` 操作会影响共享命名
空间。值按字节保存，变量名精确匹配且区分大小写。

可在创建事务前用 `RuleSet::with_global_state(&state)` 显式选择此命名空间，令普通
SecLang `GLOBAL` 读写在独立加载的规则集之间共享。事务在创建时沿用其规则集选定的
绑定；新的独立 `Engine::load` 默认仍相互隔离，除非显式绑定。宿主操作与规则动作
访问相同的普通值。`RuleSet::collections()` 返回的通用 `CollectionStore` 是另一套
集合数据存储；其 `Collection::Global` 枚举项不是规则可见的 `GLOBAL` 根，不会隐式
关联。两种 API 均显式持有内存状态，单次操作同步，不添加全局单例或过期行为。
