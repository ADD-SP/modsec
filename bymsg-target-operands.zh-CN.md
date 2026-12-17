# `SecRuleUpdateTargetByMsg` 操作数

原生解析器接受普通未加引号和双引号括起的目标操作数；单引号目标会被拒绝。消息选择器可独立使用单引号（也可与裸目标组合）。指令关键字按 ASCII 字母大小写不敏感处理。消息选择器仍采用精确且区分大小写的匹配：大小写不同的选择器不会匹配大小写不同的规则消息。

```apache
SecRuleUpdateTargetByMsg KiWi ARGS_GET:basket
SecRule TX:fruit "@streq pear" "id:40001,phase:1,pass,log,msg:'KiWi'"
```

此示例将名为 `basket` 的 GET 参数添加到消息恰好为 `KiWi` 的规则中。指令关键字可使用小写，语义相同。消息操作数和目标操作数可分别独立地加引号或不加引号。目标语义及支持的目标系列保持不变。

本次改动不扩展 `SecRuleUpdateTargetByTag`、标量 TX 原始添加行为或终止后缀语法。实测范围与限制见 `verification/gaps/T2249-BYMSG-ORDINARY-OPERANDS-001.md`。
