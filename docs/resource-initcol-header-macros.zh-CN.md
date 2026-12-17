# RESOURCE `initcol` 中的请求头宏

`initcol:resource` 的绑定值支持带键请求头宏。例如：

```apache
SecAction "id:900095,phase:1,initcol:resource=%{REQUEST_HEADERS:X-Bucket},pass,nolog"
```

带键选择器通过现有请求变量解析器求值。支持冒号和点号形式，`REQUEST_HEADERS` 变量族名称不区分大小写。对于重复的匹配请求头，此路径选择最后一个值，与实测 v3.0.17 行为一致。字面量和 TX 资源键保持不变。

**已知兼容性差异：** v3.0.17 接受空选择值并将其作为空 RESOURCE 键。当前 Rust 集合绑定拒绝空键，因此请求头缺失或为空时，对 RESOURCE 执行 setvar 会失败。完整支持需要改变现有空键绑定约定，本次限定范围内不包含此改动。请参阅 PR #1031 及其关联的匹配对照证据；此处不宣称完全兼容。

本文仅描述普通合成标签及 `initcol:resource` 选择器路径，不规定其他宏上下文或一般请求头顺序。
