# 当前规则成员选择

对于简单的非链式规则，目标变量 `RULE:severity` 和 `RULE:logdata` 只选择
当前正在求值规则声明的元数据。severity 以原生数字级别返回（Emergency 0
至 Debug 7）；数字 severity 保留原数字。`RULE:logdata` 返回配置的字面动作值。
元数据缺失时不产生候选值；显式空值 `logdata:''` 则产生一个空值。现有
`RULE:id` 和 `RULE:msg` 行为保持不变。选择仅限本次调用，邻接规则和后续事务
不会继承这些成员。

本支持不声称链式规则归属、默认动作元数据、其他拼写/大小写或保留消息宏展开
具有兼容性。这些形式不会因本实现而扩大支持范围；此处也不进行链式规则降级或
链元数据传播。

可用以下命令复现正向、空/缺失及邻接规则控制测试：

```sh
cargo test -p modsec --test rule_messages --locked rule_severity_and_logdata_are_current_rule_members_only
```

回归仅使用合成水果标签和事务内存状态。
