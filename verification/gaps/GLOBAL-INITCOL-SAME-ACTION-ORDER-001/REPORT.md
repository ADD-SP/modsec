# GLOBAL-INITCOL-SAME-ACTION-ORDER-001 / 同一动作中 GLOBAL 初始化顺序

- **Category / 类别:** Observable GLOBAL collection binding behavior / 可观察的 GLOBAL 集合绑定行为.
- **Status / 状态:** Narrow implementation and regression added. Exact original native results and assigned native variant measurements are preserved with same-file current-Rust results below. / 已加入窄范围实现与回归。下文保存原始原生结果、指定原生变体测量及当前 Rust 同文件结果。
- **First reported / 首次报告:** public PR #816 comment 7759335859; comparison used integrated product SHA `9057591bffae2a935bc97cf2cf050ba09b0b666a` and prior product SHA `24d831ca2c6fd559956a2f7c5d99d6c23cd53950`.
- **Scope / 范围:** Literal `initcol:global=fruit` and `setvar:GLOBAL.label=seed` in one ordinary SecAction. No identity/session, configured real store, external I/O, clocks, or interventions. This is not a claim about general persistent collection policy. / 普通 SecAction 中的字面量初始化及赋值。不涉及身份/会话、真实存储、外部 I/O、时钟或干预；不声称适用于一般持久集合策略。

## Original minimized case / 原始最小用例

```apache
SecRuleEngine On
SecAction "id:95800,phase:1,pass,nolog,initcol:global=fruit,setvar:GLOBAL.label=seed"
SecRule GLOBAL:label "@unconditionalMatch" "id:95801,phase:1,pass,log,t:none,msg:'global-label',logdata:'%{MATCHED_VAR}'"
```

Public paired observation in #7759335859: native v3.0.17 accepted 2 rules; the synthetic sequence completed phase calls successfully and emitted zero messages. Rust on both measured commits continued normally and emitted rule 95801 `global-label` with `seed`. Native accepted the split control (initializer in 95800 and literal setvar in separate 95802) and emitted `seed`, as did Rust. The original report also measured a split combined GLOBAL/header fixture over 16 cases with zero differing records. These facts distinguish same-action behavior from cross-rule data persistence; they do not identify native internal binding state.

## Expanded native and same-file Rust comparison / 扩展原生及同文件 Rust 对照

### Computed TX label ordering / 计算 TX 标签顺序

Assigned designer agent-4308's final native matrix is retained as artifact `8c787bad-edd8-4757-9411-a995cf614d53` (SHA-256 `74a12b5a859cd29cd7cab1d21826affb1d66f6e2fb059e3a935eb002754233c4`). It includes 42 exact accepted fixtures and 756 synthetic transactions, public return values, rule-message TSV, both action orders, initial/changed/empty/missing values, same-action versus separate declarations, repeated binding, cross-transaction selected bucket reads/writes, deletion and sibling controls. Native observed same-declaration TX assignment/removal regardless of whether `initcol:global=%{TX.bucket}` appears before or after it; separate declarations remain ordered. Missing and empty macro values select the initialized empty-string bucket. The artifact retains physical configs, C++ source, inputs, raw results, environment and limitations. It makes no claim about sessions, clocks, concurrency, other backends, or broad parity.

On the same action-order fixture shapes, Rust previously expanded the GLOBAL label at the `initcol` action position; this selected the old label when `initcol` preceded a same-action TX assignment. The implementation now retains the last initializer expression until that rule's actions finish, then expands it against resulting TX state and activates the binding after the rule. Thus same-action GLOBAL accesses continue using the old binding and later rules use the new one. Permanent regression `same_action_tx_label_is_used_by_global_binding_in_either_order` covers both textual orders, initial `apple` versus changed `pear`, selected-namespace writes and a fresh transaction read. Existing static and separate-declaration controls remain covered by this target. The full native matrix artifact is the designer's measurement; this Rust regression is a focused author check, not a claim that its test ran all 42 native fixtures.

指定设计者 agent-4308 的最终原生矩阵保存在 artifact `8c787bad-edd8-4757-9411-a995cf614d53`（SHA-256 `74a12b5a859cd29cd7cab1d21826affb1d66f6e2fb059e3a935eb002754233c4`）。包含 42 个已接受的精确夹具和 756 个合成事务、公共返回值、规则消息 TSV、两种动作顺序、初始/变更/空/缺失值、同一声明与独立声明、重复绑定、跨事务所选桶读写、删除及兄弟命名空间控制。原生观察到同一声明的 TX 赋值/删除无论位于 initcol 前后均会影响选择；独立声明仍遵循声明顺序。缺失和空宏值选择已初始化的空字符串桶。Artifact 保留物理配置、C++ 源码、输入、原始结果、环境和局限；不涉及会话、时钟、并发、其他后端或广泛兼容性声明。

Rust 此前在 initcol 动作位置展开标签；当 initcol 位于同一动作列表 TX 赋值之前时会选中旧标签。现实现保留最后一个初始化表达式，在规则动作完成后依据最终 TX 状态展开，并在规则结束后启用新绑定。因此同规则 GLOBAL 访问仍使用旧绑定，后续规则使用新绑定。永久回归 `same_action_tx_label_is_used_by_global_binding_in_either_order` 覆盖两种文本顺序、`apple` 初始值与变更后的 `pear`、所选命名空间写入及新事务读取。现存静态及分离声明控制仍由此测试目标覆盖。完整原生矩阵是设计者测量；Rust 回归是聚焦作者检查，并非声称运行了全部 42 个原生夹具。

The assigned native-only runner (agent-3788) recovered the exact inline minimal combined/split configs from #7759335859; its original artifact was unavailable, so new reversed and extended inputs are explicitly not claimed byte-identical to the unavailable old TSV. Native source, every physical rule/input file, environment, raw native output/stderr, Rust output, comparison observations, and scripts are committed under `verification/gaps/evidence/global-initcol-same-action-order/`; corresponding immutable source bundle: artifact `ea28f203-a882-418a-a196-421b30421249`, SHA-256 `cd972c9244b5b6229934e95a37f1ac183236b8490389f22736192a3814e73ca0`.

Native command: `g++ -std=c++17 native.cpp -o native $(pkg-config --cflags --libs modsecurity)`; then `bash run.sh <evidence-dir>`. Native `pkg-config` and runtime report v3.0.17; archive hash matches Appendix A (`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`). Native built and all 12 configurations accepted; connection/URI/request-header/response-header results were `1`. The six exact-combined/reversed/split and seeded controls plus six bound/unbound key controls are specified by the committed fixtures. Rust used the exact same physical rules and TSVs, shared one loaded ruleset and one in-memory `GlobalCollection` per configuration across ordered fresh transactions, and emitted identical ordered `(case, rule id, message, logdata)` rows for every one of the 12 configurations. Rust phases were `Continue`; native phase methods all returned `1`. No Rust host getter was equated with native internals.

Observed distinctions: exact combined and reversed minimized inputs emit no messages, split emits `seed`; seeded combined/reversed preserve Tamarind across fresh/repeat, while split sets seed; empty header assignment creates a present empty value (count 1, `[]`, empty matcher) including fresh-after-empty; A=pear bound before changing to B=plum plus Guava writes A in either declaration order, B absent; B previously bound writes/reads Guava; initially unbound first transaction shows absent both before/after binding but next transaction's pre-binding reads see Guava while bound plum is absent. These observations are recorded independently; cross-transaction storage presence is not treated as reused transaction binding. All six expanded variant configurations had ordered native/Rust message equality.

Reproduce Rust with `mkdir -p /tmp/t1585-rust-out && bash verification/gaps/evidence/global-initcol-same-action-order/run-rust.sh "$PWD" /tmp/t1585-rust-out && python3 verification/gaps/evidence/global-initcol-same-action-order/compare-rust.py /tmp/t1585-rust-out`; the script temporarily copies the checked-in `rust_probe.rs` into the crate's examples, runs each exact fixture with `cargo run --locked --quiet -p modsec --example t1585_probe`, and removes the temporary copy. Comparison script checks ordered message rows; raw native and Rust outputs are committed. The product test command `cargo test -p modsec --test global_keyed_reader --locked` passed with 17 tests at `d0b4f03663c16635ba6bd926db46b60ae0329ddc`.

## Implementation and regression / 实现与回归

`evaluate.rs` now retains the previously selected GLOBAL key throughout the current matched action list and commits `InitGlobal`'s new key at the existing action-list completion point. This general action-order handling does not special-case rule IDs or inputs. The integration regression pre-populates fruit/label with `Tamarind`, runs both declaration orders, verifies the subsequent reader observes only the pre-existing bound value, and separately checks the root namespace write. It does not treat a fresh transaction's storage contents as proof of reused binding.

Command: `cargo test -p modsec --test global_keyed_reader --locked` — passed, 17 tests executed. Rust host binding assertions are explicitly Rust-only; they are not claimed as native introspection.

## Reproduction provenance and limits / 复现来源与局限

Native executable source, shared physical fixtures, raw outputs, environment, exact commands, installed version and source archive provenance are in public #816 comment 7759335859 and its cited author report; the preceding 12-config native-only report/artifact contains the new per-case source and results. This author independently consumed those same physical fixtures in Rust and preserved each ordered row; the tests are bounded to these ordinary synthetic inputs, not general equivalence proof. No instrumentation or production C++ linkage was used.

## 中文说明

本记录限定于普通 SecAction 中字面量 `initcol:global=fruit` 与 `setvar:GLOBAL.label=seed` 同时出现的顺序问题。原始精简规则及其原生 v3.0.17 与 Rust 结果见公开 PR #816 评论 7759335859。原生在合并动作版本接受规则并未记录该读取消息；逆序同样无消息；拆分后原生及 Rust 均记录 `seed`。另有 12 组同一物理规则/输入的原生及 Rust 有序日志逐条相同，包含 Tamarind 跨新事务保留、空值与缺失区别，以及已绑定 A/B 和未绑定控制。

实现将 GLOBAL 新绑定延至当前匹配动作列表完成后。永久 Rust 回归覆盖预置 `Tamarind` 及两种动作声明顺序。该测试命令执行 17 项并通过；扩展用例的原生/Rust 原始数据、共享规则与输入、可运行客户端及环境记录均保存在证据目录。测试仅使用离线合成果标签，不涉及真实身份、会话、存储服务、时钟、外部流量或安全干预。
