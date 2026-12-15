# Web 应用标识

`SecWebAppId` 配置纯元数据，并通过内置变量 `WEBAPPID` 提供给规则。规则集加载后不可变；共享该规则集的事务读取相同配置值。省略指令时，`WEBAPPID` 解析为空字节串。重复指令按源码顺序替换有效值。此功能仅提供配置元数据，不识别用户，也不访问外部存储。

示例：

```apache
SecWebAppId fruit-orchard
SecRule WEBAPPID "@streq fruit-orchard" "id:10001,phase:1,pass"
```

当前加载器会明确拒绝空值或带引号的标识，不会静默忽略格式错误的指令。
