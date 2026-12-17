# Ordinary form-value patterns (T-2597)

## English

Scope: offline, synthetic fruit forms through public safe Rust and original
ModSecurity 3.0.17 C++ interfaces, ordinary positive standalone ARGS_POST value
patterns, pass/log, audit disabled. This is not the form-name collection repair.
Public starting receipt: PR #1247 comment 7823170581 (T-2590 discussion only).
No other task checkout, private evidence, historical engine execution, archives,
external requests, instrumentation, detector/security tests or broad suites used.

Baseline engine: `6e371ff253010e67ac61b2b23f8cb6279dc41599`.
First repair: `38a5ba15b8cb7db6364dadffc74fbcd1bad88c16`.
Six configs × five fresh labelled transactions are retained in `before/`. The
native literal and combined-literal controls agree with baseline Rust. Pattern
capture gives `[pear][pear]` rather than `[pear][peach]`; capture-independent name
assignment gives the selector spelling rather than `ARGS_POST:plum`. The two
roots remain separate in `verification/gaps/FORM-VALUE-PATTERN-*.md`.

`after/` retains Rust observations for the original six configurations and two
new controls (multiple selected keys and capture without assignments). Original
native outputs are reused unchanged; only the two new native configurations
were additionally executed. Eight configs × five transactions agree, including
literal, repeated, interleaved, singleton, nonmatching and GET controls, adjacent
read-after-write TX assignments and the combined metadata/literal-label control.
Comparisons retain TX.trace/names/copy/1, message order, rule ID, message/logdata,
successful phases and no intervention. No normalization of observed fields.
Native callback output is discarded; audit disabled: no complete log-channel
claim. TX union semantics are explicitly separate concurrent work, not changed.

Versions: pkg-config and runtime `ModSecurity v3.0.17 (Linux)`;
release tar SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
`rustc 1.100.1 (20ddd0171 2026-11-25)`;
`cargo 1.100.1 (3acc79c0c 2026-11-05)`;
`rustc 1.102.0-nightly (cb1dc3302 2026-12-11)`.
No dependencies or lockfile changed. Cargo flags are inherited, not replaced.

Reproduce from repository root:

```sh
bash verification/form-value-pattern/reproduce.sh /tmp/form-value-replay
cargo test -p modsec --locked --test request_fields form_value_pattern::ordinary_form_value_pattern_capture_and_concrete_name -- --exact
cargo test -p modsec --locked --test request_fields form_value_pattern::ordinary_form_value_pattern_grouping_and_capture_only -- --exact
cargo test -p modsec --locked --test request_fields form_value_pattern::ordinary_form_value_pattern_boundary_and_host_attachment_error -- --exact
```

The three regressions were individually executed and passed during development.
The last uses different fruit/key names and valid empty/nonmatching bodies and
checks the safe Rust host API's typed duplicate-attachment rejection without
altering the original body. This Rust-specific contract has no native analogue.
An initial client build used nonexistent convenience APIs and failed; corrected
before all observations. An initial integration-module path failed compilation;
corrected before the three passing selected tests. Those failed attempts are not
passes or executions. No broad result is reused. Current-head clean locked build,
selected affected regressions including §2.1, nightly formatting and all-target
Clippy receipts are tracked separately on the PR, not inferred from this report.

Design: retain each hit's own capture/subject; resolve pattern identity from the
selected key; exclude patterns from literal reverse order; select/replay native
first-seen key groups with stable within-key occurrence order. Publish paired
capture before each adjacent TX expansion, including downstream readback. The
capture-only control protects final capture independent of action scheduling.
No public API, parser, dependencies, ownership or unsafe contract changes.

§6.4: changes are safe Rust. However corrected TX values and selected candidate
projections can become inputs to later rules, including explicitly configured
native detector operators. This potential indirect consumer set was reported to
Driver for independent scope disposition; ordinary QA here does not execute or
substitute for Safety checks. No blanket empty-inventory or safety proof claim.
Independent review and integrated confirmation remain required; gaps stay open.
Limits: no chain, multiMatch, target-update, negated, binary-form, non-form-body,
other family, full-log or complete compatibility claim.

## 中文

范围为离线、合成水果表单，经公开接口核对原版 ModSecurity 3.0.17 与 Rust。
仅普通正向独立 ARGS_POST **值**模式、pass/log，关闭审计；不是表单名称集合修复。
起点为公开 #1247 评论 7823170581；没有访问其他任务的私有证据、历史引擎、归档，
没有外部请求、插桩、检测器/安全测试或全量测试。

基线和首次修复 SHA 见英文段。`before/` 保存六个配置各五个独立事务的原始输出。
字面量及组合字面量对照原先一致；值模式捕获错误地重复首个捕获，具体名称错误地
保留选择器拼写。两个根因分别登记在 FORM-VALUE-PATTERN 两条 Gap 中。
`after/` 保存修复后的 Rust 输出及两个新增原版对照。原版已确认输出不重复执行，
共八个配置各五个事务一致，涵盖重复、交错、单项、不匹配、GET、相邻 TX 读写、
组合元数据和字面标签，以及多名称和无赋值的最终捕获对照。

比较 TX.trace/names/copy/1、消息顺序、ID、文本/logdata、阶段成功和无干预；
不规范化观察值。原版回调丢弃，审计关闭，因此不宣称覆盖全部日志通道。
TX 联集由独立并行任务负责。本次无依赖、锁文件或公开 API 变更。
版本、发布包校验值、完整复现命令和三个可单独选择的回归见上文。
第三项用不同水果和字段名、空值和不匹配输入，并检查 Rust 主机 API 的重复挂载
类型化错误及原值不变；此契约不做原版对照。早期客户端 API 和模块路径编译错误
已修正，不计测试通过。三个开发回归通过；当前提交的干净锁定构建、§2.1 等定向
回归、nightly 格式及全目标 Clippy 分开在 PR 留档，不推断为已通过。

实现按物理候选配对捕获和主题，使用实际字段名，避免字面量反序路径，按实测首次
遇到的字段分组并保留组内顺序，在每个相邻 TX 赋值展开前发布对应捕获。
纯安全 Rust，但改变后的 TX 和候选可能被后续显式检测器规则消费；已报告 Driver
独立确定 §6.4 间接对象。这里的普通测试不执行检测器，也不替代 Safety。
不宣称空安全清单或安全证明。Gap 等待独立集成确认后才能关闭。
不覆盖链、multiMatch、目标更新、否定、二进制表单、其他集合或全部兼容性。
