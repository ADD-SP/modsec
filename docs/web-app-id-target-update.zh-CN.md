# 使用 WEBAPPID 更新规则目标

`SecRuleUpdateTargetById` 接受裸标量目标 `WEBAPPID`。例如，最初检查 `REQUEST_METHOD` 的规则也可以检查已配置的应用标签：

```apache
SecWebAppId fruit
SecRule REQUEST_METHOD "@streq fruit" "id:10001,phase:1,pass,msg:'application label',logdata:'label=%{WEBAPPID}'"
SecRuleUpdateTargetById 10001 "WEBAPPID"
```

该指令会追加目标，不会替换规则原有目标。此用法需要配置 `SecWebAppId` 值。此行为仅用于元数据匹配。本文不涉及目标排除或删除。
