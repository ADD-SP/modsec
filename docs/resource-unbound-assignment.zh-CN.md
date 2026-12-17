# 普通未绑定 RESOURCE 赋值与字面谓词

对于普通规则级字面成员赋值 `setvar:RESOURCE.member=value`，在执行 `initcol:resource` 前进行的赋值既不会被丢弃，也不会绑定到空键，而是写入独立的未绑定 RESOURCE 命名空间。未选择键时，同一事务中后续未绑定赋值、RESOURCE 宏读取及直接字面值谓词（`SecRule RESOURCE:member ...`）可以观察到这些值；之后的 `initcol:resource=...` 会改为选择具名命名空间，因此未绑定值不可见。成员不存在时属于空选择，即使谓词取反也不匹配；已存在但值为空的成员仍是候选值，可满足取反谓词。未绑定值仍保存在规则集的集合存储中，新事务在绑定键之前也能读取。冒号和点号成员写法行为相同。已绑定赋值行为以及宿主 `ResourceCollection::bind` 校验不变。

此范围有意限定为普通字面成员赋值及直接字面值谓词；不涵盖动态选择器、删除/过期或宿主创建的空绑定。必须区分未绑定值与显式绑定集合中的缺失成员。配对证据及限制见 `crates/modsec/tests/collection_state.rs（模块 `resource_binding_action`）` 和 `verification/gaps/T-2239-unbound-direct-value.md`。公开引用的原始物理夹具不可用；重建证据均明确标注为重建。
