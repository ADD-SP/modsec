# 按规则 ID 更新转换

除现有消息和严重级别元数据更新外，`SecRuleUpdateActionById` 还支持可执行的 `t:` 转换。配置加载时解析已注册转换；未知名称会导致配置加载失败。无论更新指令位于规则之前还是之后，都会按更新指令顺序应用于匹配的规则 ID。默认转换和规则原有转换先执行，更新转换随后追加。`t:none` 仅清除更新指令中累计的转换（包括此前更新指令），不会清除默认或规则原有转换。其他不支持的动作更新仍会报错。

```apache
SecRule REQUEST_METHOD "@streq APPLE" "id:42320,phase:1,pass,t:lowercase"
SecRuleUpdateActionById 42320 "t:uppercase"
```

操作符接收原始 lowercase 转换及更新 uppercase 转换后的输入。不存在的规则 ID 不产生效果。当前仅支持这一有界更新子集；其他动作更新名称不会被静默接受。
