# 普通参数名称候选项观测

本证据仅涵盖普通、非链式、非 `multiMatch` 的 `ARGS_NAMES`、`ARGS_GET_NAMES` 和 `ARGS_POST_NAMES` 选择器。不涵盖斜杠选择器、模式、规则链、`multiMatch`、审计记录或 ModSecurity 总体兼容性。

## 证据索引与端点状态

**当前/最新配对 AFTER 证据为 AFTER5**，不是历史 `REPORT.md` 叙述或更早的 `after*.assertions.txt`。参与设计者 agent-5430 测量精确生产检查点 `2b0db2f72f6ae9bd78116786933b6357b31c79bf`；该提交是本 PR head 的祖先，且 `crates/modsec/src/engine/evaluate.rs` 字节相同。它与实际任务 fork BEFORE `34482c9ce239322e5d5be15df22922aa3a923cb2` 配对。先阅读 `evidence/after-final/AFTER5-REPORT.md`。AFTER5 原始文件名为 `*.native-after5.raw`、`*.rust-after5.raw`；规范化记录为 `*.after5.normalized.json`；七个夹具比较为 `after5.comparison.json`；显式断言为 `after5.assertions.txt`；命令/输出、版本及输入哈希记录分别为 `after5-build-run.log`、`after5-versions.txt`、`after5.inputs-*.sha256`。这些独立文件构成本检出中的源码证据包；此处不存在 `designer-after-final.tar.gz`，不声称有该归档或其摘要。BEFORE 源码包与公开夹具位于 `evidence/before/`，完整公开评论在 `public-comment.md`，源码归档 SHA-256 为 `e07e333ef1b2c23635b8aecd596f0d6272bfb539ae6d10a94630b7c601776c9c`。较早的 `after-bare` 和 AFTER1–AFTER4 文件仅作为历史端点保留。参与设计者证据是作者侧测量，不是独立验证。

公开的精确 `duplicate.conf` 已在 `crates/modsec/tests/request_fields.rs` 中设永久回归：五个成功匹配的查询/表单物理候选会产生五次增量，可由阶段 3 规则 229102 观察；阶段 2 仍仅保留一条消息 229101，内容为 `ARGS_NAMES:PeAcH=peach`。新鲜的仅值负例保留零计数且无消息。根因为通用动作调度器原先未将这些普通名称集合纳入现有候选重放谓词。修复按成功候选调度普通 TX setvar，同时保持规则消息只记录一次。

字面选择器夹具由另一项永久回归单独覆盖。测试断言原始物理拼写 `ARGS_NAMES:PEACH`、精确首条消息/日志数据、两次 TX 效果及查询顺序下的阶段 3 规则 229111，而非选择器文字本身。同一测试反转两个查询项，并断言精确的 `ARGS_NAMES:Peach` TX 身份及阶段 3 见证规则 229113；还包含一个无 TX 写入且无消息的新鲜负例。最新 AFTER5 的 `2b0db2f` 配对 BEFORE/AFTER 证据验证了字面精确/反向顺序、单条保留消息、后续 TX 观测及全部七个限定夹具（每端 650 条有序规范化阶段/最终记录；阶段快照并非唯一事件）；完整既有断言通过。AFTER5 中，原始 native stdout 与 BEFORE 字节一致，Rust stdout 与 AFTER4 一致。证据来自参与设计者，而非独立审查者。结论仅适用于这些有限合成用例，不作总体兼容性声明。

验证：`cargo test --workspace --locked` 在 `841dfa4f4fc3eca98c52da7961f63ed327d7e573` 通过；同一生产内容的 `cargo clippy --workspace --all-targets --locked -- -D warnings` 通过。`cargo +nightly fmt --all -- --check` 首次发现新增代码格式问题，修复后在 `5839b160899a7c29a755c6217c89c54faef9054e` 通过。`request_fields` 二进制在该 SHA 下 100 项测试全部通过。工作区测试包含既有 §2.1 phase1 测试；可直接运行 `cargo test -p modsec --test phase1 --locked`。

未新增或修改 FFI/unsafe 代码；无项目自写 unsafe 对象受影响。未新增依赖。原生对照仅为参与设计者的源码配对运行，非独立证据。不涉及官方套件、流量、真实策略或安全场景。

## 与集成主线变更的共存检查

任务分支仅与主线合并一次，主线端点为 `a0d98f0e135f679c826b0313af7dbc16044eec2a`；合并结果为 `e975c7e7cbde2c5a054d0c15b88dfc4c687f6e57`。主线在 `evaluate.rs` 增加 RESOURCE 选择器候选上下文及重放资格，与普通候选调度存在交叠。新增回归 `crates/modsec/tests/collection_state/resource_binding_action.rs` 中的 `resource_binding_action::resource_and_argument_name_effects_coexist_without_replay_cross_talk`，在同一事务中检查绑定的合成 RESOURCE 成员及重复查询/表单参数名称；精确断言 RESOURCE 仅产生一次效果、参数名称产生五次效果、phase-3 见证和日志数据顺序，以及 fresh negative 中 RESOURCE 保持一次、参数名称效果为零且仅有 RESOURCE 见证。此项是集成源码上的 Rust 回归，不是新增组合情形的原生实现对照；不据此宣称跨引擎兼容。已请求参与设计者 agent-5430 对精确合并端点配对复测，尚待回复。

集成端点检查分别为：`cargo test -p modsec --test collection_state --locked`（108 项通过）、`cargo test -p modsec --test request_fields --locked`（100 项通过）、`cargo test -p modsec --test phase1 --locked three_independent_transactions`（选中的 §2.1 测试通过）、`cargo clippy -p modsec --all-targets --locked -- -D warnings` 及 `cargo +nightly fmt --all -- --check` 通过。各检查分别记录，不替代配对测量。
