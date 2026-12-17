# Metadata-only implicit defaults / 仅元数据规则的隐式默认行为

## English

Baseline: `63b1e3678b3f7fd4d1f9995f4a6f01494908e547`, integrating #1189 and #1190. `rust-before.raw` preserves the original 22-case run (eight supported metadata forms and three invalid forms, with/without explicit phase-1 pass/log). Without an explicit default, all eight valid forms wrongly reject. Minimal counterexample: `SecRuleEngine On` followed by `SecRule REQUEST_METHOD "@streq GET" "id:248701,msg:'apple'"`.

Unmodified public native APIs accept id-only and metadata-only rules, default them to phase 1, emit ordinary matching logs, and do not intervene. GET/POST/GET use three independent transactions. The final expanded matrix has 96 cases: 12 action lists × four defaults (absent, phase-1 pass/log, phase-1 pass/nolog, phase-2 pass/log) × preceding/following placement. 72 accept, 24 reject on both engines. 216 transactions agree on phase completion, log presence and no intervention. Cases repeat placement for the absent default deliberately; this is a bounded deterministic comparison, not a random-count claim. Individual labels plus a combined quoted numeric-label control are included. Native raw messages retain id, message, data, tags, revision, version, severity, accuracy and maturity for inspection. Existing native unquoted numeric-label behavior is unchanged.

The fix removes only the obsolete processing-work admission predicate. Existing validation still requires a valid nonzero unique rule id, validates phase/actions/operators/variables, and prohibits disruptive actions on chain children. The already-existing implicit phase/log paths and label readback do the work; no synthetic processing action is inserted. Two previous rejection assertions directly contradicted native evidence: they are replaced with positive loading and execution assertions, not removed coverage. Other expectations remain. The new tests cover each metadata declaration, directive casing, combined label readback, default placement, logging suppression, mismatch, transaction reuse/isolation, invalid declarations and unsupported variables. Existing transform-only, whole-TX rejection, method-source restrictions and §2.1 regressions are retained.

Reproduce from repository root: `bash verification/metadata-defaults/reproduce.sh`. To refresh saved outputs, redirect the two probe invocations as shown in the script to `native.raw` and `rust-after.raw`, then run `python3 verification/metadata-defaults/summarize.py`. `environment.txt` records versions, flags and release archive checksum. Released source inspection: `src/rule_with_actions.cc`, `RuleWithActions::executeActionsAfterFullMatch` runs default non-disruptive actions; it does not unconditionally execute a default disruptive action. No source edits or instrumentation were used. Only local synthetic method/fruit declarations, no CRS inputs/transactions, network traffic, external destinations or security experiments.

Local targeted validation: `cargo test -p modsec --locked --test default_action_groups --test phase1`: 51 + 105 passed, 2 existing optional CRS checks ignored (not requested in this scope). Initial compile failure from the newly unused `effective_pass` was fixed by removing the dead local. An initial test used unquoted numeric metadata and incorrectly expected both fields; it now uses quoted numeric operands, preserving the existing unquoted behavior. Formatting: `cargo +nightly fmt --all -- --check` passed. Exact-head clean build, all-target Clippy and integrated regression results are reported separately on the PR.

No dependencies, public API, FFI, unsafe implementation, contract, layout, ownership or synchronization changed. §6.4 direct/indirect review: only ordinary rule admission changes; newly admitted rules enter identical compiler/evaluator/readback paths already reachable by the same declarations with `phase:1`. No project-written unsafe object or invariant is affected. Existing optional FFI operator implementations are not modified. This is ordinary functional compatibility evidence, not a safety proof or full compatibility claim. T2487-001 remains open pending independent integrated verification.

## 中文

基线为 `63b1e3678b3f7fd4d1f9995f4a6f01494908e547`，包含 #1189、#1190。`rust-before.raw` 保存最初 22 组结果：八种有效元数据及三种无效声明，分别有无显式第一阶段 pass/log 默认值。没有显式默认值时，八种有效声明均被错误拒绝。最小反例为 `SecRuleEngine On` 加 `SecRule REQUEST_METHOD "@streq GET" "id:248701,msg:'apple'"`。

未经修改的官方公开 API 接受仅 id 或仅元数据的规则，默认第一阶段执行，匹配时产生日志且没有干预。GET/POST/GET 分别使用独立事务。最终矩阵共 96 组：12 种动作列表 × 四种默认值（无、第一阶段 pass/log、第一阶段 pass/nolog、第二阶段 pass/log）× 默认指令在前/在后。两端均接受 72 组、拒绝 24 组；216 个事务的阶段完成、日志有无及无干预结果一致。无默认值的顺序控制有意重复，不计随机验证数量。包含各单独标签及带引号数字标签的组合控制，原始日志保留全部标签供核查；原有无引号数字标签行为不变。

修复仅删除过时的“必须有处理动作”准入判断，继续验证非零唯一 id、阶段、动作、操作符和变量，继续禁止链子项的干预动作。沿用既有隐式阶段、日志和标签读回路径，不插入虚构动作。两个与官方证据冲突的旧拒绝断言替换为加载及执行的正向断言，其余覆盖与预期保留。新增回归覆盖单独及组合标签读回、指令大小写、默认指令位置、日志抑制、不匹配、事务隔离、非法声明和未支持变量；保留转换动作、整体 TX 拒绝、受限方法源及 §2.1 回归。

从仓库根目录执行 `bash verification/metadata-defaults/reproduce.sh`。更新证据时将脚本中的两端输出分别保存到 `native.raw`、`rust-after.raw`，再执行 `python3 verification/metadata-defaults/summarize.py`。环境、版本、参数和发布包校验和见 `environment.txt`。阅读官方 `src/rule_with_actions.cc` 的 `RuleWithActions::executeActionsAfterFullMatch` 确认执行默认非干预动作，不无条件执行默认干预动作；未修改或插桩官方实现。仅使用本地合成方法与水果标签，无 CRS 输入或事务、外部流量、外部目的地或安全策略实验。

本地定向命令 `cargo test -p modsec --locked --test default_action_groups --test phase1`：51 + 105 通过，两个原有可选 CRS 检查忽略。本范围未要求运行这些检查。首次编译发现无用的 `effective_pass`，已删除；首次数字标签测试误用无引号格式，已改带引号格式并保留原行为。nightly 格式检查通过。精确提交的干净构建、全目标 Clippy 和集成回归在 PR 分别报告。

无依赖、公共 API、FFI、unsafe 实现、契约、布局、所有权或同步变更。§6.4 直接及间接范围核对：仅改变普通规则准入，新接收声明进入的编译、执行和读回路径原本已可通过相同声明加 `phase:1` 到达，未影响项目自写 unsafe 对象或不变量；未修改可选 FFI 操作符。本证据限普通功能兼容性，不是安全证明或完整兼容性结论。T2487-001 等待独立集成复验，尚未关闭。
