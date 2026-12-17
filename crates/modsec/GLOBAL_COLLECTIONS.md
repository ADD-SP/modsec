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
transaction.create_for("fruit", "color", b"red".as_slice())?;
assert!(transaction.update_for("fruit", "color", b"green".as_slice())?);
assert_eq!(transaction.delete_for("fruit", "color")?, Some(b"green".to_vec()));
# Ok::<(), modsec::collections::CollectionError>(())
```

The `*_for(scope, member, ...)` operations provide scoped create, update,
read, set and delete. Empty scope is exactly the legacy unscoped key. Scoped and legacy keys use distinct internal key variants; arbitrary Rust strings, including NUL in either scope or member, remain unambiguous and supported. Empty member strings and empty byte values are supported. Create does not overwrite, update reports missing members with
`false`, and delete returns the old bytes once. Scopes are literal and
case-sensitive. These limits apply only to this host API, not evaluator
normalization or any native API.

This is the collection primitive and integration seam, not SecLang action
dispatch. A later evaluator/action integration should bind the shared handle
to each transaction and route GLOBAL variable operations to this API; this
change deliberately does not add or accept new rule syntax. Storage is
in-memory and has no file persistence. Host bindings expose `set_expiry_at`,
`set_expiry_after` (with an explicit instant), and `get_at`. At the deadline,
readback returns `None` and removes the entry; setting expiry on an absent
member creates an unreadable empty entry. This does not add rule syntax or
change rule expiry behavior. `CollectionStore` locking is
per operation; transaction-local bindings do not take a global lock themselves.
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
operations and no additional global singleton.

```rust
use modsec::collections::GlobalCollection;
use std::time::{Duration, UNIX_EPOCH};
let globals = GlobalCollection::new();
let binding = globals.bind();
let now = UNIX_EPOCH + Duration::from_secs(10);
binding.set_for("fruit", "label", b"apple".as_slice())?;
binding.set_expiry_after("fruit", "label", now, Duration::from_secs(5))?;
assert_eq!(binding.get_at("fruit", "label", now + Duration::from_secs(5))?, None);
# Ok::<(), modsec::collections::CollectionError>(())
```

# GLOBAL 集合组件

`collections::GlobalCollection` 是 GLOBAL 变量的显式内存所有者。由宿主/应用
保存一个实例；仅在需要共享命名空间时克隆它。每个事务调用 `bind()`，得到事务
本地句柄；各个 `get`、`create`、`update`、`set` 和 `delete` 操作会影响共享命名
空间。值按字节保存，变量名精确匹配且区分大小写。

`*_for(scope, member, ...)` 提供带作用域的创建、更新、读取、设置和删除。空作用域
与原有未分区键完全相同。作用域键与旧式键使用不同的内部键类型；作用域或成员中可包含 NUL，仍能无歧义地区分。允许空成员名和空字节值。
创建不覆盖已有值；更新对缺失成员返回 `false`；删除只返回一次旧字节。作用域按字面
值和大小写匹配。这些限制仅适用于此宿主 API，不改变求值器规范化，也不代表原生 API
具有相同行为。

该组件是集合原语及集成接口，并非 SecLang 动作分派。后续求值器/动作集成应将共享
句柄绑定到每个事务，并通过此 API 路由 GLOBAL 变量操作；本次变更不会新增或接受
规则语法。存储仅在内存中，不提供文件持久化。宿主绑定提供 `set_expiry_at`、
`set_expiry_after`（显式起始时刻）和 `get_at`。到达截止时刻时读回为 `None` 并删除条目；
对缺失成员设置过期会创建不可读的空条目。这不会新增规则语法或改变规则过期行为。
`CollectionStore` 按单次操作
加锁；事务本地绑定自身不获取全局锁。
可在创建事务前用 `RuleSet::with_global_state(&state)` 显式选择此命名空间，令普通
SecLang `GLOBAL` 读写在独立加载的规则集之间共享。事务在创建时沿用其规则集选定的
绑定；新的独立 `Engine::load` 默认仍相互隔离，除非显式绑定。宿主操作与规则动作
访问相同的普通值。`RuleSet::collections()` 返回的通用 `CollectionStore` 是另一套
集合数据存储；其 `Collection::Global` 枚举项不是规则可见的 `GLOBAL` 根，不会隐式
关联。两种 API 均显式持有内存状态，单次操作同步，不添加全局单例。
