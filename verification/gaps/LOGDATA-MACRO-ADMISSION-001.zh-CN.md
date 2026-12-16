# LOGDATA-MACRO-ADMISSION-001

**类别/状态：** 语义差异；实现候选，待独立复验。  
**范围：** 普通 `logdata` 宏族准入，包括 `SecAction` 和 `SecRule`；不涉及 message 宏准入、action-update 语法或赋值执行。  
**来源：** 公开 Engine #861 报告 #7763626778，原版 v3.0.17 对照；实现基线 `f24ff26208b1861fdd9dc94274d4beec6be1b164`。

原版加载器会在事务执行前拒绝保留文本中的 `GROVE:rind` 和 `REQUEST_BASENMAE`，包括条件未匹配的普通 `SecRule`。此前 Rust 会接受规则，并可能在运行时报告 `InvalidMacro`。空成员 `RULE:`/`RULE.` 是相关格式错误回归；裸 `RULE` 和非空未知 `RULE` 成员仍有效。

当前实现会在编译 `logdata` 时检查宏族，同时保留已知内置宏族及已注册扩展名称。此处不声称保留文本可求值已注册扩展：现有运行时展开路径未接收变量注册表。`msg` 语义保持不变；其他目标及 action-update 语法不变。键控标量 `DURATION` 和计数选择器的既有错误仍有测试覆盖。

## 复现与证据

参与设计的成员记录了原版测量，工件为 `3402e0cf-4082-4163-bf0f-e0565452f860`（SHA-256 `68046aefebda4f1466fa2f9d49fb8787ce5266141016f02b3e51c566c8e6805a`）。归档包含源码/夹具、命令、允许记录的环境与构建来源及原始输出；这是设计证据，并非独立验证。恢复工件后可运行 `/tmp/t1695-families/reproduce.sh`。原版 v3.0.17 在 action 和 rule 保留文本中均于第 3 行、事务开始前拒绝两种错误引用，提示为 “Expecting a variable”。控制项接受 `RULE`、`RULE:rind`、`RULE.rind`、`RULE.id`、`REQUEST_BASENAME` 和缺失的 `TX.rind`；规则/事务观测及限制见工件。

作者回归：`cargo test -p modsec --test duration_text_admission --locked`。相同物理夹具上的 Rust 修复前后配对执行、完整有序事务读回及独立验证仍未完成。不宣称完全兼容。
