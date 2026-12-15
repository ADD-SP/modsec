# T-1255 — 按消息选择的附加目标（阶段 1）

## 范围与状态

Rust 加载器现支持 `SecRuleUpdateTargetByMsg`：消息须为非空单引号或双引号字面量，目标限一个正向 `REQUEST_HEADERS:<name>`。匹配精确且区分大小写；新候选追加，原目标保留。其他目标形式及匹配到非请求变量规则时返回结构化加载错误。本增量不实现目标移除或禁用规则。

## 证据

Rust 回归：任务版本执行 `cargo test -p modsec --test target_update --locked`。两条同消息规则及不同消息控制验证后加果实请求头和原目标；负向测试断言畸形语法为 `LoadErrorKind::Syntax`，排除、缺少选择器、不支持变量及匹配到不支持规则均为 `LoadErrorKind::Unsupported`。

原生配对设计实测：证据 artifact `a8ee96e0-9778-4d76-ac1c-7e525a0b3b05`（`T-1255-native-message-additive-evidence.tar.gz`，SHA-256 `14ffedcca0beb13421ca7586e5bbef8a80ef2bac7aeea52ab89b0a29a635a4aa`），含三个物理配置和原始结果。未修改的安装库及 pkg-config 均报告 v3.0.17，库与上游归档构建产物一致。恢复目录 `/tmp/t1255-native` 后运行 `./reproduce.sh`（C++17 公开 `RulesSet::loadFromUri`；编译命令见英文报告）。基线、精确 `orchard` 和不同 `orchard-other` 配置均以结果 3 成功加载，解析错误为空。按 new/original/none/both 四个独立果实头事务，基线日志 ID 为 `[]/[125501,125502,125503]/[]/[125501,125502,125503]`；精确选择器为 `[125501,125502]/[125501,125502,125503]/[]/[125501,125502,125503]`；不同选择器与基线一致。因此实测精确选择作用于两个同消息规则，不作用于不同消息规则，并保留原目标及规则顺序。这是实际原生行为，不是仅凭源码推断。

原生范围限于 ASCII 字面消息、阶段 1、普通请求头、三条规则和规则后的单次更新；未覆盖不支持形式。两侧使用不同 harness，但配置语义和四种输入对应。未测试移除、排除、禁用、攻击或外部流量。原生源码路径和环境校验见 artifact README；源码仅作佐证，不代替实测结论。
