# 裸动作更新元数据标签

## 范围与证据

本次通过生成的语句语法接纳 `SecRuleUpdateActionById` 中未加引号的动作列表字段；字段仍由既有动作列表及更新语义校验，不增加动作名称，也不改变优先级。

配对加载探测使用原版 `/opt/modsecurity-3.0.17` / 已安装的公开 v3.0.17（`modsec-rules-check`），配置为 `SecRuleEngine On`、普通 `SecRule REQUEST_METHOD "@streq GET" "id:42301,phase:1,pass,msg:base"` 及一个更新指令。命令形式：`modsec-rules-check /tmp/bare.conf`。`msg:fruit`、`tag:fruit`、`msg: fruit`、`tag: fruit`、`msg:apple,tag:pear` 均成功加载（1 条规则）；裸指令操作数 `msg`、`tag`、`msg fruit`、`tag fruit` 均以 `Expecting an action` 拒绝。本任务只实现单 token 的 `msg:fruit` 和 `tag:fruit`，不实现含空格列表。

Rust 运行时 KAT 使用相同形态的普通请求变量规则及合成 GET 请求，并从事务消息观察到 `fruit-message`、`fruit-tag` 和带引号消息控制。命令：`cargo test --locked -p modsec --test action_update`（19 项通过）。未执行原版完整事务元数据观察；原版证据仅确认加载接受。CRLF/无末尾换行、缺少操作数、后续声明、重复/不存在目标及正例/未命中/新事务的原版配对行为仍未覆盖。Rust KAT 覆盖这些行结束格式、缺少操作数、未命中 ID、重复新事务和后续控制声明，但不构成原版配对结果。

其他检查：`cargo test --locked --workspace`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、`cargo +nightly fmt --all -- --check`。均通过（workspace 全部测试及 doctests 通过）。
