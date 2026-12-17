# Ordinary debug verbosity / 普通调试日志级别

This implementation accepts `SecDebugLogLevel` values `0`, `4`, and `5`; all other values are explicitly unsupported and rejected. The default is `0`. A configured `SecDebugLog` destination is opened during loading even at level zero, but ordinary transaction processing writes no debug records at that level. Level 4 retains the engine's existing phase and evaluated-rule/message-retention diagnostic records. Level 5 adds `Audit log engine was not set.` once per transaction when the effective audit engine mode at the logging phase is `Off`; it does not append this record when the mode is enabled. The record is based on transaction configuration, not rule-message text.

The synchronous Rust `Observer::on_rule_context` callback is the host-facing projection for ordinary rule evaluations: `RuleObservation` carries the actual transaction token, phase, rule ID, and matched boolean. It works independently of `SecDebugLog` and does not render or claim to reproduce native debug-log strings. It reports the rule result, not selector/operator intermediate values or request bytes. The file sink's `rule_evaluated` records are separately level-4 gated and likewise contain no selector/operator inputs.

An author-side public v3.0.17 comparison using synthetic `X-Fruit` labels observed at level 4 lines such as `(Rule: 4101) Executing operator "StrEq" with param "pear" against REQUEST_HEADERS:X-Fruit.` followed by `Rule returned 1.` / `Rule returned 0.` For its three-transaction, single-value fixture the native log had 29 lines; this engine's level-4 format is intentionally a smaller structured diagnostic projection, not a string-compatible clone. Native target lines expose values at higher levels; this API and our debug file do not. Duplicate-header traversal order differed in the measured fixture, so this observation does not support claims about multi-value ordering. See the linked paired verification evidence and `verification/gaps/` entry for scope and reproduction.

Levels 1–3 and 6–9 are not implemented. In particular, measured upstream records at levels 6 and 7 were identical to level 5 in the sampled ordinary profile; this implementation does not claim those settings. Level-five behavior is limited to the measured disabled-audit-engine lifecycle record. See `debug_log_level()` Rustdoc and the debug-level regression tests for API examples and current coverage. The grouped `rule_observer_context` regressions exercise matching and nonmatching benign values, phases, and transaction attribution. This narrow projection does not implement general selector/operator tracing.

## 中文

当前实现仅接受 `SecDebugLogLevel` 值 `0`、`4` 和 `5`；其他值明确不支持并拒绝。默认值为 `0`。即使级别为零，配置的 `SecDebugLog` 目标也会在加载时打开，但普通事务处理不会写入调试记录。级别 4 保留引擎现有的阶段及规则求值/消息保留诊断记录。级别 5 在日志阶段的有效审计引擎模式为 `Off` 时，每个事务额外写入一次 `Audit log engine was not set.`；模式启用时不会写入。该记录依据事务配置状态，而非规则消息文本。

同步 Rust `Observer::on_rule_context` 回调是普通规则求值的宿主接口：`RuleObservation` 携带实际事务标识、阶段、规则 ID 和匹配布尔值。该接口独立于 `SecDebugLog`，不会渲染或声称复现原生调试日志字符串。它报告规则结果，不报告选择器/操作符中间值或请求字节。文件接收器的 `rule_evaluated` 记录则单独受级别 4 控制，同样不包含选择器/操作符输入。

作者对公开 v3.0.17 的良性合成 `X-Fruit` 标签进行比较时，在级别 4 观察到类似 `(Rule: 4101) Executing operator "StrEq" with param "pear" against REQUEST_HEADERS:X-Fruit.` 的行，随后是 `Rule returned 1.` / `Rule returned 0.`。其三事务单值夹具的原生日志共 29 行；本引擎级别 4 格式是有意精简的结构化诊断投影，并非逐字兼容副本。原生较高级别日志会暴露目标值；本 API 和本引擎调试文件均不会。测量夹具中的重复请求头遍历顺序不同，因此该观察不支持多值顺序兼容声明。范围和复现见配对验证证据及 `verification/gaps/` 条目。

级别 1–3 和 6–9 尚未实现。特别是，在抽样的普通配置中，上游级别 6 和 7 与级别 5 的记录相同；本实现不声称支持这些设置。级别 5 仅覆盖测得的“审计引擎禁用”生命周期记录。分组回归 `rule_observer_context` 使用良性值测试匹配/不匹配、阶段及事务归属。此窄接口尚未实现通用选择器/操作符跟踪。API 示例和当前覆盖范围见 `debug_log_level()` Rustdoc 及调试级别回归测试。
