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

该组件是集合原语及集成接口，并非 SecLang 动作分派。后续求值器/动作集成应将共享
句柄绑定到每个事务，并通过此 API 路由 GLOBAL 变量操作；本次变更不会新增或接受
规则语法。存储仅在内存中，不提供过期或文件持久化。`CollectionStore` 按单次操作
加锁；事务本地绑定自身不获取全局锁。
