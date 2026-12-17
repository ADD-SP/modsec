# Ordinary debug verbosity / 普通调试日志级别

This implementation accepts `SecDebugLogLevel` values `0`, `4`, and `5`; all other values are explicitly unsupported and rejected. The default is `0`. A configured `SecDebugLog` destination is opened during loading even at level zero, but ordinary transaction processing writes no debug records at that level. Level 4 retains the engine's existing phase and evaluated-rule/message-retention diagnostic records. Level 5 adds `Audit log engine was not set.` once per transaction when the effective audit engine mode at the logging phase is `Off`; it does not append this record when the mode is enabled. The record is based on transaction configuration, not rule-message text.

Levels 1–3 and 6–9 are not implemented. In particular, measured upstream records at levels 6 and 7 were identical to level 5 in the sampled ordinary profile; this implementation does not claim those settings. Level-five behavior is limited to the measured disabled-audit-engine lifecycle record. See `debug_log_level()` Rustdoc and the debug-level regression tests for API examples and current coverage.

## 中文

当前实现仅接受 `SecDebugLogLevel` 值 `0`、`4` 和 `5`；其他值明确不支持并拒绝。默认值为 `0`。即使级别为零，配置的 `SecDebugLog` 目标也会在加载时打开，但普通事务处理不会写入调试记录。级别 4 保留引擎现有的阶段及规则求值/消息保留诊断记录。级别 5 在日志阶段的有效审计引擎模式为 `Off` 时，每个事务额外写入一次 `Audit log engine was not set.`；模式启用时不会写入。该记录依据事务配置状态，而非规则消息文本。

级别 1–3 和 6–9 尚未实现。特别是，在抽样的普通配置中，上游级别 6 和 7 与级别 5 的记录相同；本实现不声称支持这些设置。级别 5 仅覆盖测得的“审计引擎禁用”生命周期记录。API 示例和当前覆盖范围见 `debug_log_level()` Rustdoc 及调试级别回归测试。
