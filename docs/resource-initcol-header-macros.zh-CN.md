# RESOURCE `initcol` 中的请求头宏

`initcol:resource` 的绑定值支持带键请求头宏。例如：

```apache
SecAction "id:900095,phase:1,initcol:resource=%{REQUEST_HEADERS:X-Bucket},pass,nolog"
```

带键选择器通过现有请求变量解析器求值。支持冒号和点号形式，`REQUEST_HEADERS` 变量族名称不区分大小写。对于重复的匹配请求头，此路径选择最后一个值，与实测 v3.0.17 行为一致。字面量和 TX 资源键保持不变。

空选择值可作为空的规则选定 RESOURCE 键使用。普通规则赋值、过期更新和成员清除均使用内部规则键路径；公开宿主 `bind_resource("")` 仍严格拒绝空键。因此，缺失请求头与显式空请求头会指向同一空键。跨事务赋值和清除由定向回归测试覆盖。

公开 PR 评论 #7795102242 报告了清除路径交互：此前通过空键清除会返回 `InvalidCollectionKey`。修复使规则清除与赋值一样使用内部键绑定，不放宽宿主校验。永久回归先通过缺失请求头选出的键写入 `plum`，再于后续事务清除，最后验证更晚的读取不再匹配。匹配的源码构建 native AFTER 报告所记录的有限夹具中，有序消息与阶段结果均为 70/70；精确版本、来源和局限见[差距记录](../verification/gaps/DYNAMIC-INITCOL-RESOURCE-MACRO-001/README.zh-CN.md)。本文不对未测组合或一般兼容性作声明。

本文仅描述普通合成标签及 `initcol:resource` 选择器路径，不规定其他宏上下文或一般请求头顺序。命令、观测及局限见[范围证据记录](../verification/gaps/DYNAMIC-INITCOL-RESOURCE-MACRO-001/README.zh-CN.md)。
