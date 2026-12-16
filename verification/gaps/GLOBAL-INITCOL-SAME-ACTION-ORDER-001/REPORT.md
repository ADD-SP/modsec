# GLOBAL-INITCOL-SAME-ACTION-ORDER-001 / 同一动作中 GLOBAL 初始化顺序

- **Category / 类别:** Observable GLOBAL collection binding behavior / 可观察的 GLOBAL 集合绑定行为.
- **Status / 状态:** Narrow implementation and regression added. The public native measurements below establish the reported original minimal case. The assigned native variant measurements are pending; do not infer them from this report. / 已加入窄范围实现与回归。下列公开原生测量支持所报告的最小原例。指定的原生变体测量待完成；不得据此推断变体行为。
- **First reported / 首次报告:** public PR #816 comment 7759335859; comparison used integrated product SHA `9057591bffae2a935bc97cf2cf050ba09b0b666a` and prior product SHA `24d831ca2c6fd559956a2f7c5d99d6c23cd53950`.
- **Scope / 范围:** Literal `initcol:global=fruit` and `setvar:GLOBAL.label=seed` in one ordinary SecAction. No identity/session, configured real store, external I/O, clocks, or interventions. This is not a claim about general persistent collection policy. / 普通 SecAction 中的字面量初始化及赋值。不涉及身份/会话、真实存储、外部 I/O、时钟或干预；不声称适用于一般持久集合策略。

## Original minimized case / 原始最小用例

```apache
SecRuleEngine On
SecAction "id:95800,phase:1,pass,nolog,initcol:global=fruit,setvar:GLOBAL.label=seed"
SecRule GLOBAL:label "@unconditionalMatch" "id:95801,phase:1,pass,log,t:none,msg:'global-label',logdata:'%{MATCHED_VAR}'"
```

Public paired observation in #7759335859: native v3.0.17 accepted 2 rules; the synthetic sequence completed phase calls successfully and emitted zero messages. Rust on both measured commits continued normally and emitted rule 95801 `global-label` with `seed`. Native accepted the split control (initializer in 95800 and literal setvar in separate 95802) and emitted `seed`, as did Rust. The original report also measured a split combined GLOBAL/header fixture over 16 cases with zero differing records. These facts distinguish same-action behavior from cross-rule data persistence; they do not identify native internal binding state.

## Implementation and regression / 实现与回归

`evaluate.rs` now retains the previously selected GLOBAL key throughout the current matched action list and commits `InitGlobal`'s new key at the existing action-list completion point. This general action-order handling does not special-case rule IDs or inputs. The integration regression pre-populates fruit/label with `Tamarind`, runs both declaration orders, verifies the subsequent reader observes only the pre-existing bound value, and separately checks the root namespace write. It does not treat a fresh transaction's storage contents as proof of reused binding.

Command: `cargo test -p modsec --test global_keyed_reader --locked` — passed, 17 tests executed. Rust host binding assertions are explicitly Rust-only; they are not claimed as native introspection.

## Reproduction provenance and limits / 复现来源与局限

Native executable source, shared physical fixtures, raw outputs, environment, exact commands, installed version and source archive provenance are in public #816 comment 7759335859 and artifact `6888715a-c7f9-4df4-99e9-9206ae9e768c` (SHA-256 `20035235240f4e0783c2fc3043901e06f14c556c1a836e314de0e3acf40d038c`). That report states: installed pkg-config/runtime ModSecurity `3.0.17`; official source archive hash `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; native client compiled with `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` and Rust clients built using locked Cargo. Its minimal case is an already-measured public source and result, not a new native run by this author. No native result is asserted for reversed action order, seeded Tamarind→fresh sequence, absent vs empty distinctions, or session/storage identity beyond what the cited public report expressly records. No instrumentation or production C++ linkage was used.

Native matched fixture/variant outputs from the assigned author-side observation are to be appended here after receipt. Until then the behavior claim is bounded to the exact original case and the implementation is not asserted independently conformant for other orderings or namespace states.

## 中文说明

本记录限定于普通 SecAction 中字面量 `initcol:global=fruit` 与 `setvar:GLOBAL.label=seed` 同时出现的顺序问题。原始精简规则及其原生 v3.0.17 与 Rust 结果见公开 PR #816 评论 7759335859。原生在合并动作版本接受规则并未记录该读取消息；拆成不同 SecAction 后原生及 Rust 均记录 `seed`。不能把跨事务数据持久化与事务绑定复用混为一谈，也不能从 Rust 的宿主状态接口推断原生内部状态。

实现将 GLOBAL 新绑定延至当前匹配动作列表完成后。永久 Rust 回归覆盖预置 `Tamarind` 及两种动作声明顺序。该测试命令执行 17 项并通过。指定原生变体尚待测量；因此本报告不宣称这些变体已与原生一致。测试仅使用离线合成果标签，不涉及真实身份、会话、存储服务、时钟、外部流量或安全干预。
