# `SecRuleUpdateTargetByMsg` 操作数

原生解析器接受普通未加引号和双引号括起的目标操作数；单引号目标会被拒绝。消息选择器可独立使用单引号（也可与裸目标组合）。指令关键字按 ASCII 字母大小写不敏感处理。消息选择器仍采用精确且区分大小写的匹配：大小写不同的选择器不会匹配大小写不同的规则消息。

```apache
SecRuleUpdateTargetByMsg KiWi ARGS_GET:basket
SecRule TX:fruit "@streq pear" "id:40001,phase:1,pass,log,msg:'KiWi'"
```

此示例将名为 `basket` 的 GET 参数添加到消息恰好为 `KiWi` 的规则中。指令关键字可使用小写，语义相同。消息操作数和目标操作数可分别独立地加引号或不加引号。目标语义及支持的目标系列保持不变。

单引号选择器仅接受单个词元；也接受空的单引号选择器。包含空白的选择器必须使用双引号（例如 `"golden damson"`）。空选择器的接受与规则消息缺失是不同问题：配对用例中，匹配的无消息规则仍产生其正常 TX 效果，而空选择器不会选中该规则。

单引号多词形式 `'golden damson'` 会作为语法错误拒绝，不会被静默忽略或解释成部分选择器。此限制仅针对 ByMsg 消息操作数语法。

本次改动不扩展 `SecRuleUpdateTargetByTag`、标量 TX 原始添加行为或终止后缀语法。实测范围与限制见 `verification/gaps/T2249-BYMSG-ORDINARY-OPERANDS-001.md`。
