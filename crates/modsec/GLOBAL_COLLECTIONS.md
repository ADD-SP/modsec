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
read, set and delete. Empty scope is exactly the legacy unscoped key. For
non-empty scopes, the store key is encoded as `scope + NUL + member`; therefore
NUL is reserved and rejected in either component with
`CollectionError::InvalidGlobalKey`. Empty member strings and empty byte values
are supported. Create does not overwrite, update reports missing members with
`false`, and delete returns the old bytes once. Scopes are literal and
case-sensitive. These limits apply only to this host API, not evaluator
normalization or any native API.

This is the collection primitive and integration seam, not SecLang action
dispatch. A later evaluator/action integration should bind the shared handle
to each transaction and route GLOBAL variable operations to this API; this
change deliberately does not add or accept new rule syntax. Storage is
in-memory and has no expiry or file persistence. `CollectionStore` locking is
per operation; transaction-local bindings do not take a global lock themselves.

# GLOBAL 集合组件

`collections::GlobalCollection` 是 GLOBAL 变量的显式内存所有者。由宿主/应用
保存一个实例；仅在需要共享命名空间时克隆它。每个事务调用 `bind()`，得到事务
本地句柄；各个 `get`、`create`、`update`、`set` 和 `delete` 操作会影响共享命名
空间。值按字节保存，变量名精确匹配且区分大小写。

`*_for(scope, member, ...)` 提供带作用域的创建、更新、读取、设置和删除。空作用域
与原有未分区键完全相同。非空作用域的存储键编码为 `scope + NUL + member`，因此任一
部分含 NUL 都会返回 `CollectionError::InvalidGlobalKey`。允许空成员名和空字节值。
创建不覆盖已有值；更新对缺失成员返回 `false`；删除只返回一次旧字节。作用域按字面
值和大小写匹配。这些限制仅适用于此宿主 API，不改变求值器规范化，也不代表原生 API
具有相同行为。

该组件是集合原语及集成接口，并非 SecLang 动作分派。后续求值器/动作集成应将共享
句柄绑定到每个事务，并通过此 API 路由 GLOBAL 变量操作；本次变更不会新增或接受
规则语法。存储仅在内存中，不提供过期或文件持久化。`CollectionStore` 按单次操作
加锁；事务本地绑定自身不获取全局锁。
