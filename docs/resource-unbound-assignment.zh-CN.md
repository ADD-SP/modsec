# 普通未绑定 RESOURCE 赋值

实测表明，在 `initcol:resource` 之前执行的普通规则级 `setvar:RESOURCE.member=value` 会正常完成，但不会创建值。同一事务稍后、绑定之后以及新事务中的读取仍为空。这与已绑定集合中的缺失成员不同。已绑定赋值行为和宿主 `ResourceCollection::bind` 校验保持不变。基于源码构建的 v3.0.17 配对观测及其重建限制保存在 `verification/T2119-resource-rhs/`。

范围仅限普通赋值；不涵盖动态选择器、删除/过期或宿主创建的空绑定。`crates/modsec/tests/resource_binding_action.rs` 保留未绑定、后续绑定、新事务和格式错误输入的控制测试。
