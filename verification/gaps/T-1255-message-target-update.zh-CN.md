# T-1255 — 按消息选择的附加目标（阶段 1）

## 范围与状态

Rust 加载器现支持 `SecRuleUpdateTargetByMsg`：消息须为非空单引号或双引号字面量，目标限一个正向 `REQUEST_HEADERS:<name>`。匹配精确且区分大小写；新候选追加，原目标保留。其他目标形式及匹配到非请求变量规则时返回结构化加载错误。本增量不实现目标移除或禁用规则。

## 证据

Rust 回归：任务版本执行 `cargo test -p modsec --test target_update --locked`。新测试包含两条同消息规则及一条不同消息控制，验证后续添加的 fruit 请求头和原目标均可匹配，不同消息规则不匹配新增字段；按顺序选择首个命中规则。

已安装原版 v3.0.17（`pkg-config --modversion modsecurity` 为 `3.0.17`，库为 `/usr/local/lib/libmodsecurity.so.3.0.17`）。本轮作者未独立运行原版行为对照；配对行为结论仍待验证。源码检查显示 `src/rules_exceptions.cc::loadUpdateTargetByMsg` 保存消息/变量对，`src/rule_with_operator.cc::getVariablesExceptions` 按消息选择。这只是源码证据，不是配对运行结果。

复现命令：`cargo test -p modsec --test target_update --locked`。宣称兼容前，须用相同合成规则和请求头在安装的 v3.0.17 上做运行对照。
