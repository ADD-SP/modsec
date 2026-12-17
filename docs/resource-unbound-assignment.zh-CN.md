# 普通未绑定 RESOURCE 赋值

实测表明，在 `initcol:resource` 之前执行的普通 `setvar:RESOURCE.member=value` 会正常完成且不报错，也不会创建持久或事务内 RESOURCE 值。后续读取仍为空，包括之后绑定及新事务中的读取。这与显式绑定集合中的缺失成员不同；已绑定写入行为保持不变。保留的对照证据覆盖冒号/点号 RHS 形式以及字面量/TX RHS。宿主绑定校验不变。

范围仅限普通合成规则赋值，不代表动态选择器、删除/过期或其他集合族行为。证据及重建限制见 `crates/modsec/tests/resource_binding_action.rs` 和 `verification/T2119-resource-rhs/`。
