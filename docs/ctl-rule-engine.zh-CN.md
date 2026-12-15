# 事务局部规则引擎模式

`SecRule` 或 `SecAction` 中受支持的 `ctl:ruleEngine` 动作会将当前事务的有效模式改为 `DetectionOnly`。因此，phase 1 启动动作会影响该阶段后续动作及之后阶段的调用。它不会修改不可变的共享 `RuleSet`；每个新事务从规则集配置的模式开始。当前实现仅覆盖实测的 `DetectionOnly` 值；其他值会产生规则加载错误。

```apache
SecRuleEngine On
SecAction "id:1,phase:1,pass,nolog,ctl:ruleEngine=DetectionOnly"
```

参阅[英文测量与回归记录](../verification/gaps/T1077-ctl-rule-engine.md)及[英文指南](ctl-rule-engine.md)。
