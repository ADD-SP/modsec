# Ordinary debug verbosity / 普通调试日志级别

The `SecDebugLogLevel` grammar is one or more ASCII decimal digits, with leading zeroes allowed. Values are retained without clamping in the nonnegative native `int` domain (`0..=i32::MAX`); signs, quotes, fractions and values outside that representable domain return typed load errors. The effective public accessor returns `i32` rather than the former `u8`. Native overflow behavior is not claimed or tested. A destination is optional: without `SecDebugLog`, loading retains the level in memory without opening or writing a debug file. The default is `0`. A configured `SecDebugLog` destination is opened during loading even at level zero, but ordinary transaction processing writes no debug records at that level. Level 4 retains the engine's existing phase and evaluated-rule/message-retention diagnostic records. Level 5 adds `Audit log engine was not set.` once per transaction when the effective audit engine mode at the logging phase is `Off`; it does not append this record when the mode is enabled. The record is based on transaction configuration, not rule-message text.

The synchronous Rust `Observer::on_rule_context` callback is the host-facing projection for ordinary rule evaluations: `RuleObservation` carries the actual transaction token, phase, rule ID, and matched boolean. It works independently of `SecDebugLog` and does not render or claim to reproduce native debug-log strings. It reports the rule result, not selector/operator intermediate values or request bytes. The file sink's `rule_evaluated` records are separately level-4 gated and likewise contain no selector/operator inputs.

An author-side public v3.0.17 comparison using synthetic `X-Fruit` labels observed at level 4 lines such as `(Rule: 4101) Executing operator "StrEq" with param "pear" against REQUEST_HEADERS:X-Fruit.` followed by `Rule returned 1.` / `Rule returned 0.` For its three-transaction, single-value fixture the native log had 29 lines; this engine's level-4 format is intentionally a smaller structured diagnostic projection, not a string-compatible clone. Native target lines expose values at higher levels; this API and our debug file do not. Duplicate-header traversal order differed in the measured fixture, so this observation does not support claims about multi-value ordering. See the linked paired verification evidence and `verification/gaps/` entry for scope and reproduction.

Acceptance and retention of all representable digit-only levels are implemented; their complete native event streams are not. Levels 1–3 retain no currently implemented file events, and levels 6 and above retain the existing level-five subset. In particular, measured upstream records at levels 6 and 7 were identical to level 5 in the sampled ordinary profile; this does not establish complete event compatibility. Level-five behavior is limited to the measured disabled-audit-engine lifecycle record. See `debug_log_level()` Rustdoc and the debug-level regression tests for API examples and current coverage. The grouped `rule_observer_context` regressions exercise matching and nonmatching benign values, phases, and transaction attribution. This narrow projection does not implement general selector/operator tracing.

## 中文

`SecDebugLogLevel` 语法为一个或多个 ASCII 十进制数字，允许前导零。在非负原生 `int` 范围（`0..=i32::MAX`）内原样保留数值，不做截断；符号、引号、小数及超出该可表示范围的值均返回强类型加载错误。公开有效值访问器由原来的 `u8` 改为 `i32`。不声称兼容或测试原生溢出行为。目标可选：未配置 `SecDebugLog` 时仅在内存中保留级别，不打开或写入调试文件。默认值为 `0`。即使级别为零，配置的 `SecDebugLog` 目标也会在加载时打开，但普通事务处理不会写入调试记录。级别 4 保留引擎现有的阶段及规则求值/消息保留诊断记录。级别 5 在日志阶段的有效审计引擎模式为 `Off` 时，每个事务额外写入一次 `Audit log engine was not set.`；模式启用时不会写入。该记录依据事务配置状态，而非规则消息文本。

同步 Rust `Observer::on_rule_context` 回调是普通规则求值的宿主接口：`RuleObservation` 携带实际事务标识、阶段、规则 ID 和匹配布尔值。该接口独立于 `SecDebugLog`，不会渲染或声称复现原生调试日志字符串。它报告规则结果，不报告选择器/操作符中间值或请求字节。文件接收器的 `rule_evaluated` 记录则单独受级别 4 控制，同样不包含选择器/操作符输入。

作者对公开 v3.0.17 的良性合成 `X-Fruit` 标签进行比较时，在级别 4 观察到类似 `(Rule: 4101) Executing operator "StrEq" with param "pear" against REQUEST_HEADERS:X-Fruit.` 的行，随后是 `Rule returned 1.` / `Rule returned 0.`。其三事务单值夹具的原生日志共 29 行；本引擎级别 4 格式是有意精简的结构化诊断投影，并非逐字兼容副本。原生较高级别日志会暴露目标值；本 API 和本引擎调试文件均不会。测量夹具中的重复请求头遍历顺序不同，因此该观察不支持多值顺序兼容声明。范围和复现见配对验证证据及 `verification/gaps/` 条目。

已实现所有可表示的纯数字级别的接受与保留，但尚未实现其完整原生事件流。级别 1–3 不保留当前已实现的文件事件；级别 6 及以上保留现有五级事件子集。特别是，在抽样的普通配置中，上游级别 6 和 7 与级别 5 的记录相同；这并不证明事件完全兼容。级别 5 仅覆盖测得的“审计引擎禁用”生命周期记录。分组回归 `rule_observer_context` 使用良性值测试匹配/不匹配、阶段及事务归属。此窄接口尚未实现通用选择器/操作符跟踪。API 示例和当前覆盖范围见 `debug_log_level()` Rustdoc 及调试级别回归测试。

## Memory-only prelude contract / 纯内存前置配置契约

Use `Engine.load("SecDebugLogLevel 9\n...")` with a line break before following directives, or `Engine.load_sources` with an ordered prelude source and rule source. The latter inserts a missing source-boundary LF. Both compile one immutable ruleset. Separate `Engine.load` calls are independent, not incremental mutation: loading the prelude and then loading rules separately does not carry its setting forward. `EngineConfig` registries and post-load host debug thresholds do not authorize or disable directive parsing. Explicit `SecDebugLog` still requests filesystem access and its errors are not suppressed. See `verification/gaps/DEBUG-PRELUDE-LOAD-001.md` for the release runner binding and bounded evidence.

可使用 `Engine.load("SecDebugLogLevel 9\n...")`，在后续指令前保留换行；也可使用 `Engine.load_sources` 按顺序传入前置配置源和规则源，后者会在源边界补上缺失的 LF。两者均编译为一个不可变规则集。单独的 `Engine.load` 调用相互独立，并非增量修改：先加载前置配置，再单独加载规则，不会继承级别。`EngineConfig` 注册表与加载后的宿主调试阈值不是启用或禁用指令解析的权限。显式 `SecDebugLog` 仍请求文件系统访问，其错误不会被吞掉。发布版 runner 的绑定及有限证据见上述 Gap 记录。

## Operator-bearing extension / 操作符信息扩展

The category-only projection described above is now supplemented by live
level-4 `operator_call`/`operator_result` records for reached non-multiMatch
request-variable streq/pm/eq pass/SetVar conditions, including chains.
Configured operand/selector text is Debug-escaped; input values and expanded
labels remain excluded. Results come from the existing evaluation, not a replay.
See [the host guide](docs/host-debug-observation.md#operator-bearing-condition-diagnostics)
and `verification/operator-rendering/`. This does not claim the full native stream.

上述仅含类别的投影现新增实际级别 4 `operator_call`/`operator_result`，
覆盖到达的非 multiMatch 请求变量 streq/pm/eq pass/SetVar 条件，包括链。
配置操作数/选择器文本经 Debug 转义；仍不包含输入值及展开标签。结果来自既有
求值而非重放。详见[宿主指南](docs/host-debug-observation.zh-CN.md)
及 `verification/operator-rendering/`；不声称覆盖原生完整事件流。
