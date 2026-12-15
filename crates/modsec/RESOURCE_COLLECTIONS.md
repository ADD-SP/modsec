# RESOURCE collection component

`collections::ResourceCollection` is an explicit safe-Rust API for binding a transaction to a literal, non-empty resource key and reading, replacing, or unsetting named byte members. Clones share the existing `CollectionStore`; separate instances are isolated. This API is not connected to SecLang `initcol`, selectors, macros, the compiler, or evaluator. These behaviors remain unverified for RESOURCE and require a separate integration task. The native v3.0.17 design measurement and its limits are documented in `verification/gaps/T907-resource-native-evidence/README.md`; the paired compatibility gap is `verification/gaps/T907-RESOURCE-BINDING-001.md`. The component API rejects an explicitly empty key, but that is not the native behavior when `initcol` is omitted: native v3.0.17 accepts omitted binding and uses a persistent empty-key scope in the measured configuration. Do not equate those cases or claim end-to-end compatibility.

```rust
use modsec::collections::ResourceCollection;
let resources = ResourceCollection::new();
let tx = resources.bind("fruit")?;
tx.set("color", b"red".as_slice())?;
assert_eq!(tx.get("color")?, Some(b"red".to_vec()));
# Ok::<(), Box<dyn std::error::Error>>(())
```

# RESOURCE 集合组件

`collections::ResourceCollection` 提供显式、安全的 Rust API：将事务绑定到非空字面资源键，并读取、替换或取消设置命名字节成员。克隆实例共享现有 `CollectionStore`；独立实例相互隔离。本 API 尚未连接 SecLang `initcol`、选择器、宏、编译器或求值器。RESOURCE 的这些行为尚未验证，须由后续独立集成任务处理。原生 v3.0.17 测量及其局限见 `verification/gaps/T907-resource-native-evidence/README.md`；配对兼容性差距见 `verification/gaps/T907-RESOURCE-BINDING-001.md`。组件 API 拒绝显式空键，但这不等于省略 `initcol` 时的原生行为：测得的 v3.0.17 配置接受省略绑定，并使用持久的空键作用域。不得混淆两者或声称端到端兼容。
