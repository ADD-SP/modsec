# SecDefaultAction severity

`SecDefaultAction` 中的 `severity:` 接受原生八种名称（`EMERGENCY`、`ALERT`、`CRITICAL`、`ERROR`、`WARNING`、`NOTICE`、`INFO`、`DEBUG`，大小写不敏感）及非负整数。无效操作数会产生加载错误。默认严重级别按阶段生效，也可在规则声明之后声明；匹配消息继承该级别，除非规则显式指定自身级别。

此执行效果不会复制到 `RULE:severity`：除非规则显式声明，否则规则元数据仍为空。匹配规则以显式级别或继承的默认级别更新事务的 `HIGHEST_SEVERITY`。不同事务状态相互独立。原生 v3.0.17 的实测范围和限制见 §5.5 记录 `SEVERITY-DEFAULT-001.md`。

`RuleMessage::severity` 保留原有可选有效动作元数据（包括继承的默认值）。`RuleMessage::message_severity()` 提供兼容原生的消息记录级别：存在时返回该级别，缺失时返回数值零，匹配 v3.0.17 保留消息的默认级别；它不改变 `RULE:severity`、`HIGHEST_SEVERITY` 或动作执行。
