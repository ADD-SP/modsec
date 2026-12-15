# RESOURCE collection component

`collections::ResourceCollection` is an explicit safe-Rust API for binding a transaction to a literal, non-empty resource key and reading, replacing, or unsetting named byte members. Clones share the existing `CollectionStore`; separate instances are isolated. This API is not connected to SecLang `initcol`, selectors, macros, the compiler, or evaluator. These behaviors remain unverified for RESOURCE and require a separate integration task. See `verification/gaps/` for §5.5 scope tracking.

```rust
use modsec::collections::ResourceCollection;
let resources = ResourceCollection::new();
let tx = resources.bind("fruit")?;
tx.set("color", b"red".as_slice())?;
assert_eq!(tx.get("color")?, Some(b"red".to_vec()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

# RESOURCE 集合组件

`collections::ResourceCollection` 提供显式、安全的 Rust API：将事务绑定到非空字面资源键，并读取、替换或取消设置命名字节成员。克隆实例共享现有 `CollectionStore`；独立实例相互隔离。本 API 尚未连接 SecLang `initcol`、选择器、宏、编译器或求值器。RESOURCE 的这些行为尚未验证，须由后续独立集成任务处理。§5.5 范围记录见 `verification/gaps/`。
