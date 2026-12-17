# Negative query-chain per-candidate effects / 负向查询链逐候选副作用

**Scope.** This record tracks a v3.0.17 observable discrepancy for ordinary synthetic fruit-label rules: a negative named `ARGS_GET:fruit` string predicate in a rule chain applies its TX assignments once per candidate on which the negated predicate succeeds, while the chain child is evaluated once. This is not a general negation-truth change. In particular, a matching `kiwi` candidate does not erase effects from a separate passing candidate; absent and all-`kiwi` cases do not trigger the chain member. Ordered candidate-specific macro expansion and sequential TX dependencies are observable.

**范围。** 本记录跟踪 v3.0.17 在普通合成水果标签规则中的可观察差异：规则链中的命名 `ARGS_GET:fruit` 字符串否定条件，会对否定条件成立的每个候选值分别执行 TX 赋值，而链子规则只求值一次。这不是通用否定真值变更。具体而言，单独匹配 `kiwi` 的候选不会抹去其他通过候选产生的副作用；参数缺失或全部为 `kiwi` 时，不触发该链成员。候选相关宏展开顺序和连续 TX 依赖均可观察。

## Evidence status / 证据状态

- Public origin: PR #1023 discussion comment #7792613939, reproduced from the complete public discussion (8 items, no next page). It reports native duplicate `skip` as `hits=2;children=1` and Rust as `hits=1;children=1` for `ARGS_GET:fruit !@streq kiwi`.
- Public source and designer BEFORE report: `evidence/before.tar.gz` (pending copy); artifact 16bb6e6c-1731-44bf-ad09-6064040fd7af, SHA-256 d69f5a46b61edb46b1cf1b42b287d30465c36f8e7f181df8b964c3a46046f6da. BEFORE is participating author evidence, not independent verification. It used actual task fork cef124f45ffdefb0ed7cd6ecd2f856df14d08414 and reports 78/242 differing transaction observations. See the complete archive report and raw outputs.
- Pairing protocol uses the same preserved physical synthetic rule files and ordered inputs for Rust and installed, unmodified public ModSecurity v3.0.17; see archive hashes, commands, versions, raw and normalized outputs. Cross-turn inode identity cannot be preserved; bytes are hash-verified after restoration.
- AFTER evidence is pending from participating Designer agent-4985 at exact production checkpoint 1a26674f52f31697af67d22395a3a52acf250097. It is author evidence, not independent verification; this record must be updated with its artifact, exact observations, and omissions before claiming paired AFTER completion.

## Implementation and regression / 实现与回归

At checkpoint 91c15ae61778e979de06d48eda4fe6097a7b1391, the evaluator's narrowly gated chain-candidate effect path was extended only for a negated `String` operator on a single ordinary named `ARGS_GET` key (no collection/wildcard target). It consumes the existing per-candidate effective-match decisions; it does not alter predicate reduction, no-candidate behavior, non-chain behavior, regex negation or unrelated selectors. Existing positive query-chain behavior remains in place.

Regression is `crates/modsec/tests/chained_rules/query_candidate_effects.rs::negated_query_chain_applies_effects_per_effectively_matching_candidate`, under the existing shared `chained_rules` target. It checks repeated and mixed fruits, both candidate orders, absent and empty values, parent and middle chain positions, gate success/failure, sequential candidate-dependent TX labels, child-once behavior and later witness effects. The existing `phase1` integration target covers §2.1. No FFI, `unsafe`, dependency, or public API changes; no §6.4 objects are affected.

## Scope and limits / 范围与限制

The evidence covers only the explicitly listed synthetic inputs, observable rule messages/TX witness outputs and installed v3.0.17 build. It does not cover other selector families, operators, collection/wildcard syntax, regex negation, non-chain `multiMatch` (separately assigned), other transaction state, CRS, or whole-engine compatibility. Native runtime library was supplied prebuilt; no instrumentation or production libmodsecurity dependency was introduced. No traffic, security tests, real policy, corpus or intervention API was used.

证据仅覆盖明确列出的合成输入、可观察规则消息/TX 见证输出和已安装的 v3.0.17 构建。不覆盖其他变量族、操作符、集合/通配语法、正则否定、非链 `multiMatch`（另行分派）、其他事务状态、CRS 或整个引擎兼容性。官方运行库为预先构建版本；未加入插桩或生产环境 libmodsecurity 依赖。未使用流量、安全测试、真实策略、语料或干预 API。
