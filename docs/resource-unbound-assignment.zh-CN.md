# 普通未绑定 RESOURCE 赋值

实测普通规则级字面成员赋值 `setvar:RESOURCE.member=value` 若发生在 `initcol:resource` 之前，则为无操作：既不会在空键下创建值，也不会写入独立的未绑定命名空间。集合绑定后的赋值仍按预期工作。这也区分了未绑定集合与已显式绑定但缺少成员的集合；宿主 `ResourceCollection::bind` 校验保持不变。

永久回归检查：未绑定赋值后读取 RESOURCE 仍为空；之后绑定并赋值可见；TX 赋值正常。覆盖冒号和点号写法、普通阶段、跨规则观察、新事务及宿主校验。无法取得公开反例的原始物理夹具；留存的配对证据包记录了重建及其局限：`verification/T2119-resource-rhs/`。
