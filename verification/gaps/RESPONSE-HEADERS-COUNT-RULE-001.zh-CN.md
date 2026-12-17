# RESPONSE-HEADERS-COUNT-RULE-001：响应头计数选择器差异

本记录也交叉引用 PR #968 中独立的锚定 `RESPONSE_HEADERS_NAMES` 计数投影修复；它不是相邻的 #962 logdata 或大小写谓词问题。历史公开观测 #7779953515 与 #7780760202 显示，36 个计数快照中有 20 个不一致：原版 v3.0.17 返回 1/2，Rust 返回 0。参与测量的设计者 agent-4647 在 PR #968 精确提交 `9f544a48f171c707d85ba5658f81781559f422d5` 上，将未修改安装版 v3.0.17 与 Rust 对照，双方使用相同物理文件 `counts.conf`、`cases.tsv` 和 `keys.txt`。

完整原始/规范化输出、源文件、命令、许可范围内的版本信息、有序表、哈希和断言保存在 [`evidence/response-header-count-001/measurement-9f544a4/`](evidence/response-header-count-001/measurement-9f544a4/)。这是实现团队参与者提供的证据，不是独立验证，也不表示 Gap 已关闭。

有限对照报告称 36/36 个有序消息/TX 快照一致，包括历史上的 20 个差异；记录了缺失、显式空值、重复值、提前与延迟附加、全新事务，以及普通字面量和总计数控制。完整限制及命令记录见证据报告。既有 #962 logdata 差异仍独立处理。本计数投影未修改 native ordering helper 调用路径；此测量不构成 §6.4 安全结论或独立确认。
