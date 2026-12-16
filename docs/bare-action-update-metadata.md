# Bare action-update metadata labels

## Scope and evidence

This increment admits an unquoted action-list field for `SecRuleUpdateActionById` through the generated statement grammar. The field remains subject to the existing action-list and action-update semantic validation; this does not add action names or change precedence.

Paired load probe, source: original `/opt/modsecurity-3.0.17` / installed public v3.0.17 (`modsec-rules-check`), using a local configuration with `SecRuleEngine On`, an ordinary `SecRule REQUEST_METHOD "@streq GET" "id:42301,phase:1,pass,msg:base"`, and one `SecRuleUpdateActionById 42301` update. Command pattern: `modsec-rules-check /tmp/bare.conf`. `msg:fruit`, `tag:fruit`, `msg: fruit`, `tag: fruit`, and `msg:apple,tag:pear` each loaded (1 rule). By contrast, bare directive operands `msg`, `tag`, `msg fruit`, and `tag fruit` each failed with `Expecting an action`. This task implements the single-token `msg:fruit` and `tag:fruit` subset only; it does not implement whitespace-containing lists.

Rust runtime KAT uses the same ordinary request-variable rule shape and synthetic GET request. It observes `fruit-message`, `fruit-tag`, and a quoted message control through transaction messages. Command: `cargo test --locked -p modsec --test action_update` (18 passed). Full paired native transaction metadata observation was not performed; native evidence here establishes load acceptance only. CRLF/no-final-newline, missing operand, following declaration, repeated transactions and absent targets are exercised by Rust KATs, but paired native behavior for those cases remains a gap. Native evidence is load-only; paired transaction metadata, positive/miss/fresh behavior remain unverified.

## 限定范围（中文）

本次通过生成的语句语法接纳 `SecRuleUpdateActionById` 中未加引号的动作列表字段；字段仍由既有动作列表及更新语义校验，不增加动作名称，也不改变优先级。

对照加载探测使用原版 `/opt/modsecurity-3.0.17` / 已安装的公开 v3.0.17（`modsec-rules-check`），配置为 `SecRuleEngine On`、普通 `SecRule REQUEST_METHOD "@streq GET" "id:42301,phase:1,pass,msg:base"` 及一个更新指令。命令形式：`modsec-rules-check /tmp/bare.conf`。`msg:fruit`、`tag:fruit`、`msg: fruit`、`tag: fruit`、`msg:apple,tag:pear` 均成功加载（1 条规则）；裸指令操作数 `msg`、`tag`、`msg fruit`、`tag fruit` 均以 `Expecting an action` 拒绝。本任务只实现单 token 的 `msg:fruit` 和 `tag:fruit`，不实现含空格列表。

Rust 运行时 KAT 使用相同形态的普通请求变量规则及合成 GET 请求，并从事务消息观察到 `fruit-message`、`fruit-tag` 和带引号消息控制。命令：`cargo test --locked -p modsec --test action_update`（18 项通过）。未执行原版完整事务元数据观察；原版证据仅确认加载接受。CRLF/无末尾换行、缺少操作数、后续声明、重复/不存在目标及正例/未命中/新事务的原版配对行为仍未覆盖。KAT 覆盖正目标及后续带引号控制规则，但不覆盖上述格式与目标排列。
