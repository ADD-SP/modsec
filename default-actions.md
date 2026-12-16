# Default actions / 默认动作

## English

`modsec::defaults::lower` lowers a quoted `SecDefaultAction` body into a typed,
phase-specific policy. The initial semantic slice supports phases 1–5,
`pass`/`deny`, `log`/`nolog`, `auditlog`/`noauditlog`, and ordered `t:`
transformations. A second quoted argument may supply additional actions.
`auditlog` and `noauditlog` are retained and inherited into observable rule-message
metadata (`RuleMessage::audit_logging`). This is an audit decision only: the
engine does not write an audit sink.
The default disruptive choice is not implicitly applied to every matching
rule: a rule with no disruptive action can match without intervention. An
explicit rule-level `block` evaluates the applicable default choice: inherited
`pass` does not deny, while inherited `deny` denies using the default status.
Explicit rule-level `pass` or `deny` remains an override. This does not
implement ModSecurity's configurable blocking evaluator. The narrow
validator-vs-block oracle evidence and remaining limits are recorded in
`verification/gaps/ACT-001.md` (open pending integrated retest). A `block`
SecDefaultAction is rejected.
An omitted default-action phase selects phase 1; if several valid `phase:`
actions occur in one declaration, the final one selects the phase (matching
v3.0.17). Repeating `SecDefaultAction` directives for the same phase remains
an error. Unsupported actions and malformed arguments return a structured error.
The integrated compiler constructs the phase-default table before resolving
rules. Defaults for phases 1–5 are accepted (one declaration per phase); a rule
with explicit `phase:N` inherits that phase policy even when declared before
the default. Inherited transformations are resolved and executed through the
rule transformation path; unknown names fail loading. This describes the
implemented subset, not full ModSecurity compatibility: available fields,
transaction state, and phase scheduling constrain execution, and actions or
variables outside the supported subset still fail explicitly. The example
below demonstrates request phases 1 and 2 only.

`inherit` applies supported rule-level disruptive, logging and transformation
overrides to a default policy. It does not compile arbitrary rule actions.
Transformations are processed in source order; `t:none` resets the accumulated
transform list at its position.

Scalar `setvar:TX.name=literal`, numeric `+N`, and `!TX.name` defaults are
compiled as post-rule actions for each matching rule in the selected phase.
The completed phase table is used, so a matching rule declared before its
`SecDefaultAction` receives the default too. Ordinary unconditional `SecAction`
participates as a matching action. Phase 1 and phase 2 are observed at their
respective request-header and request-body processing calls; nonmatching rules
do not apply a default. Unsupported targets and malformed assignments remain
load errors. Ordinary TX macros in assignment values use runtime expansion; see
the bounded evidence record for remaining native-runtime conformance status. Regression and native evidence: `verification/gaps/DEFAULT-ACTION-TX-SETVAR-001.md`.

## Compatibility evidence / 兼容性证据

### DEFAULTS-001 — `t:none` transformation reset

- Category/status: semantic difference; locally fixed, independent integrated
  confirmation open. First reproduced on pre-fix SHA
  `4e7739d12efd4e9ac6c29316160eeebaca788c1d`.
- Pinned reference: ModSecurity v3.0.17. Permanent upstream regression inputs:
  `test/test-cases/regression/transformation-none.json`, entries 1 and 2
  (both titled “Testing transformations :: t:none”); and
  `test/test-cases/regression/config-secdefaultaction.json`, entries 1 and 2
  (titles “SecDefaultAction: supporting transformation” and
  “SecDefaultAction: supporting transformation + t:none”). These fixture
  titles and positions are stable identifiers (the upstream JSON supplies no
  numeric case IDs).
- Raw action observations in those fixtures: `t:lowercase,t:none` has expected
  debug value `raaaaaaa2t5uvjq435r4q7ib3vtdjq120`; `t:none,t:lowercase` has
  expected `raaaaaaa2t5uvjq435r4q7ib3vtdjq120` with lowercase matching as
  configured by the second action. The config fixtures declare
  `SecDefaultAction "phase:2,t:lowercase,pass"`; entry 2 adds rule-level
  `t:none`. Together they establish that `none` is not an executable transform
  and is order-sensitive reset syntax, including against inherited transforms.
- Pre-fix root cause: lowering treated every `t:` argument as a transform name;
  inheritance cleared inherited transforms on the first `t:` but appended
  `none` as an ordinary transform, so it could not model reset-after-earlier
  transforms. Fix: process `t:none` as a clear operation at its position in
  both default lowering and inheritance.
- Commands: `cargo test -p modsec --locked`; upstream raw cases are available
  at `/opt/modsecurity-3.0.17/test/test-cases/regression/{transformation-none,config-secdefaultaction}.json`.
- Limit: no independent reference rerun or integrated engine confirmation in
  this task. Fixture expected logs are preserved verbatim above; semantics of
  independent earlier-vs-later transforms beyond these cases remain open.

### DEFAULTS-002 — phase selection defaults and ordering

- Category/status: load-semantics gap fixed locally; integrated test pending.
  Native v3.0.17 accepts `SecDefaultAction "deny"`, using phase 1, and accepts
  `SecDefaultAction "phase:1,phase:2,deny"`, selecting phase 2. Two separate
  declarations resolving to the same phase are still rejected.
- Evidence: with `/usr/local/bin/modsec-rules-check` linked to the pinned
  v3.0.17 installation, synthetic configurations for omitted phase and
  repeated phase both report `Test ok`; `phase:8` reports `Unknown phase: 8`;
  duplicate phase directives report `SecDefaultActions can only be placed
  once per phase and configuration context`.
- Regression: Rust lowering tests exercise omitted and repeated phase; the
  public-engine regression checks inherited block behavior and chosen status.
  On the integrated head, rerun the unfiltered locked workspace suite and required
  warning-denied build, Clippy, and nightly formatting checks before merge.

## 中文

`modsec::defaults::lower` 将带引号的 `SecDefaultAction` 内容降低为带类型的
分阶段策略。当前语义切片支持阶段 1–5、`pass`/`deny`、
`log`/`nolog`、`auditlog`/`noauditlog` 以及按顺序排列的 `t:` 转换函数。
语义降低会保留 `auditlog` 和 `noauditlog`，但规则消息会继承该审计决策并通过 `RuleMessage::audit_logging` 暴露；这只是审计决策，不会写入审计日志接收端。
第二个带引号的参数可提供附加动作。默认中断选择不会隐式应用于每个匹配规则；无中断动作的规则可匹配并继续。显式规则级 `block` 才会采用适用默认值，继承 `pass` 不拒绝，继承 `deny` 使用默认状态码拒绝。这不代表实现了 ModSecurity 可配置的阻断评估器。窄范围 validator 与 block 的 oracle 证据及未决范围记录于 `verification/gaps/ACT-001.md`（待集成复验）。`SecDefaultAction` 中的 `block` 仍明确拒绝。遇到不支持的动作或格式错误时返回结构化错误。
未指定默认动作阶段时采用阶段 1；同一声明出现多个有效 `phase:` 动作时，最后一个决定阶段（与 v3.0.17 一致）。同一阶段重复声明多个 `SecDefaultAction` 仍会报错。阶段 1–5 的默认值会先建立完整阶段表，再按规则显式的 `phase:N` 继承，即使规则声明早于默认动作。可解析的继承转换会准备并执行；未知转换加载失败。实际执行仍受规则变量、阶段调度和已实现动作/变量范围限制，不能据此声称完整 ModSecurity 兼容。可运行示例只验证请求阶段 1、2，详见下文。

`inherit` 将规则级中断、日志和转换覆盖应用于默认策略；它不会编译任意规则动作。
转换按源顺序处理；`t:none` 在其所在位置清除已累积转换。标量 `setvar:TX.name=literal`、数值 `+N` 和 `!TX.name` 默认赋值会作为所选阶段中每条匹配规则的后置动作编译。
编译器使用完整阶段规则表，因此即使匹配规则先于对应的 `SecDefaultAction` 声明，也会应用该默认值。普通无条件 `SecAction` 同样参与匹配动作。阶段 1 和阶段 2 分别在请求头和请求体处理时观察；未匹配规则不会应用默认值。不支持的目标和格式错误的赋值仍会在加载时报错。赋值 RHS 中的普通 TX 宏使用运行时展开；原生运行时对照范围见证据记录。回归及原生证据见 `verification/gaps/DEFAULT-ACTION-TX-SETVAR-001.md`。
重复的 `phase`
actions select the final valid phase. An omitted default-action phase selects
phase 1. Native v3.0.17 accepts both forms; invalid phases and duplicate
independent declarations for one phase are rejected. See DEFAULTS-002 above for
the bounded synthetic evidence. Integrated tests and gates are recorded on the
current PR head; no T316 blocker is claimed.

## Additional ordinary transformations

The byte transformation API and ordinary `SecRule` action compiler support
`t:uppercase`, `t:trimLeft`, `t:trimRight`, and `t:replaceNulls`. `uppercase`
changes ASCII lowercase bytes only. The directional trims remove ASCII whitespace
(space, tab, LF, VT, FF, CR) from the selected edge. `replaceNulls` replaces
NUL bytes with ASCII spaces; `removeNulls` remains a distinct deletion operation.
These transformations run in declared order, and later `t:none` still resets
earlier entries. This scope does not claim Unicode case mapping or broader
ModSecurity compatibility beyond exercised inputs.

中文：字节转换 API 和普通 `SecRule` 动作编译器支持
`t:uppercase`、`t:trimLeft`、`t:trimRight` 与 `t:replaceNulls`。
`uppercase` 仅转换 ASCII 小写字节；单侧 trim 从指定边缘移除 ASCII 空白
（空格、制表符、换行、垂直制表、换页、回车）。`replaceNulls` 将 NUL
字节替换为空格；`removeNulls` 仍是删除操作。转换按声明顺序执行，后续
`t:none` 仍会重置前序转换。本范围不声称支持 Unicode 大小写映射或超出已测
输入的完整 ModSecurity 兼容性。


Executable phase/default and transaction-isolation example:
[`crates/modsec/examples/default_actions.rs`](crates/modsec/examples/default_actions.rs). It
uses explicit engine mode, phase declarations and rule IDs, processes request
headers/body, and checks that a fresh transaction does not inherit TX state.
It is a bounded synthetic example, not a parity claim.

### SecAction phase omission

`SecAction` requires an explicit nonzero `id`, but its `phase` is optional and defaults to request headers (phase 1), regardless of `SecDefaultAction` phase declarations or source order. Applicable phase-1 defaults still supply supported post-rule effects; they do not reschedule the action. A permanent public regression covers both declaration orderings and fresh transactions.

### SecAction 省略阶段

`SecAction` 必须提供非零显式 `id`，但 `phase` 可省略，此时固定在请求头阶段（阶段 1），不受 `SecDefaultAction` 的阶段声明及源顺序影响。适用的阶段 1 默认动作仍可提供受支持的后置效果，但不会重新调度该动作。永久公开回归测试覆盖两种声明顺序及全新事务。

### Literal logdata defaults
Native v3.0.17 retains literal phase defaults on ordinary matching SecRule messages, including preceding declarations; explicit rule data wins and nonmatches produce no record. See verification/gaps/T803-default-logdata-native.md and raw probe output. See below for the Chinese-language summary.

### 字面量 logdata 默认值
原生 v3.0.17 会将字面量 phase 默认值保留在匹配的普通 SecRule 消息中，包括默认声明之前的规则；规则显式数据优先，不匹配则不产生记录。详见 verification/gaps/T803-default-logdata-native.md 及原始探针输出。

## Runtime TX macro RHS evidence

The engine accepts ordinary runtime TX expressions in `SecDefaultAction` and evaluates them for matching SecRules/SecActions using transaction-local state and ordinary setvar semantics. A paired native/Rust synthetic reproduction, shared physical fixture, clients, commands, raw outputs, versions and scope limits are retained in [`verification/gaps/default-action-tx-runtime-pair/README.md`](verification/gaps/default-action-tx-runtime-pair/README.md). This evidence covers RHS copying from `TX.seed`, an ordinary matching SecRule, SecAction, downstream TX reader and missing-value-to-empty behavior. It does not imply support for every expression form.

### 中文：运行时 TX 宏 RHS 证据

引擎支持 `SecDefaultAction` 中普通运行时 TX 表达式，并按事务局部状态及普通 setvar 语义对匹配的 SecRule/SecAction 求值。配对原版与 Rust 的合成复现、相同物理夹具、客户端、命令、原始输出、版本及范围限制见 [`verification/gaps/default-action-tx-runtime-pair/README.md`](verification/gaps/default-action-tx-runtime-pair/README.md)。证据覆盖从 `TX.seed` 复制 RHS、匹配的普通 SecRule、SecAction、后续 TX 读取及缺失值转为空值；不代表支持所有表达式形式。
