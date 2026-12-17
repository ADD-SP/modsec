# T2255-NAMES-PATTERN-001 证据包（简体中文）

本源代码包为参与设计者采集的修复前证据，并非独立验证。证据基于实际任务基线
`08a954ffffbca112b11b8f9a093376cbdf48d0c5`，双方客户端均由源码编译。包内含
公开 PR #1082 评论 #7800732748 及更正 #7800747051 原文、提取与哈希核验、
物理夹具、客户端源码、原始有序 stdout/stderr、规范化记录、断言和命令。

运行：`sh reproduce.sh /absolute/source/checkout 08a954ffffbca112b11b8f9a093376cbdf48d0c5 before-replay`。
仅使用隔离的合成 GET 水果标签 pass/log 夹具；不调用干预接口，也不发起网络请求。
精确观测、范围和局限见 `REPORT.md`；重复字面名称控制差异单独记录，不混入本修复。
已请求设计者针对精确生产检查点
参与设计者现已完成针对生产检查点 `ca2aadfda950608f7220fee9dd4c6fdcb2311811` 的 AFTER 对照，报告见 `PRODUCTION-AFTER-REPORT.md`，原始有序观测及规范化记录见 `after-production/`。该结果取代较早端点作为当前测量；早期端点仅作历史记录。范围限制和未解决控制项见报告。

`paired-1ceccb28/` 保存设计者截至检查点
`1ceccb28e0c262512c783621a3edf2a191a4add1` 的后续 Rust-only AFTER 证据：计数和后续
TX 效果一致，但选中水果名称消息仍有候选顺序差异。当前候选上下文修复位于
`ca2aadfda950608f7220fee9dd4c6fdcb2311811`；该版本也将动作重放限制于斜杠模式，避免改变
裸 `ARGS_GET_NAMES` 行为。已请求针对该精确检查点测量，尚未声称完成。
