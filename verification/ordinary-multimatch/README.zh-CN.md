# 不区分大小写的 multiMatch 动作

`multiMatch`、`multimatch` 及其他 ASCII 大小写形式使用相同的普通规则动作。
对 REQUEST_HEADERS 值，测试原始值和每个相邻变化后的转换结果；未变化的结果
不构成另一轮。值相同的物理请求头仍独立处理。例如：

```apache
SecRule REQUEST_HEADERS:X-Fruit "@contains ear" "id:281302,phase:1,pass,multimatch,t:none,t:lowercase,t:removeWhitespace,setvar:tx.rounds=+1"
```

`Pear` 请求头累加两次，而不是三次。如果初始值有意义，应显式初始化 TX 计数器。
无效 multiMatch 参数会被拒绝。此前不支持的目标组合仍拒绝。没有新增公开 Rust API。

请求头规则消息数量仍与原版不同；不声明名称集合、其他目标族轮次语义或完整日志
兼容性。参见[证据报告](REPORT.md)和保持开放的 Gap 记录。
