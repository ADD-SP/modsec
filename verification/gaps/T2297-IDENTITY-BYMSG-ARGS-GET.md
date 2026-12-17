# T2297-IDENTITY: ByMsg named GET argument identity

## Scope and origin

This record tracks the physical spelling of ordinary named `ARGS_GET` values
selected by a `SecRuleUpdateTargetByMsg` addition to an `ARGS_GET` original.
It does not cover selector admission/matching, collection aliases, ByTag, TX
replay, NAMES variables, chains, captures, or interventions. Public finding:
PR #1091 comment 7802410229 (reported at integrated endpoint
`34482c9ce239322e5d5be15df22922aa3a923cb2`).

Public counterexample: rule 86230 matches `ARGS_GET:twig`, the ByMsg addition is
`ARGS_GET:crate`, and GET `/orchard?CRATE=apricot` logs the selected name into
`TX.name`; subsequent rule 86231 compares it with `ARGS_GET:CRATE`. The public
report observed native `ARGS_GET:CRATE` and Rust `ARGS_GET:crate`, changing
whether rule 86231 matches. Exact historical surrounding fixture bytes were
not supplied by that report; the permanent Rust test reconstructs the stated
inputs and assertions, not unspecified file bytes.

## Implementation

ByMsg continues to store and match its existing canonical family/selector.
Compilation now marks only ByMsg-added ordinary `ARGS_GET` indices. For those
indices, evaluation reports the physical request member key already carried
by the selected candidate (`Value.key`) as `ARGS_GET:<actual-name>` in the
singular match context. Selector matching/order and ByTag are unchanged. No
value-based rediscovery is used, so duplicate physical occurrences are not
collapsed by identity lookup.

## Regression and checks

Permanent shared-binary test:
`crates/modsec/tests/target_update.rs::message_target_update_uses_physical_query_name_for_match_identity`.
It checks the public uppercase member, lowercase member, original and added
targets both hitting, later TX readback/rule, and a fresh transaction miss.

At implementation checkpoint `cba5f8c6a2a81f706a59cb670b2654c6a2a1135e`:

* `RUSTFLAGS='-D warnings' cargo test --workspace --locked` — passed.
* `cargo test -p modsec --test target_update --locked` — 52 passed.
* `cargo clippy -p modsec --test target_update --locked -- -D warnings` — passed.
* `cargo +nightly fmt --all -- --check` — passed.

Participating-Designer scratch prototype evidence reported 200/200 paired
phase snapshots equal across public case-reduction, bare, quoted, and message
miss configurations, reusing saved native BEFORE observations; native was
not rerun and these are not exact-production-checkpoint AFTER observations.
The Designer explicitly reports no production AFTER comparison yet. Rust-only
supplemental same-key controls were not native-validated. These limitations
remain open for the production paired report; no broad compatibility claim is
made here.

## 中文摘要

范围仅为 `SecRuleUpdateTargetByMsg` 添加到 `ARGS_GET` 原目标的普通命名参数值：
保留原有规范化选择键，同时让 `MATCHED_VAR_NAME`/后续 TX 读回反映实际物理参数名。
公开反例为 PR #1091 评论 7802410229：`GET /orchard?CRATE=apricot`；原报告观察到
原生记录 `ARGS_GET:CRATE`，Rust 记录 `ARGS_GET:crate`，并影响后续规则匹配。原报告
未提供完整历史配置文件字节，本回归复现其明确给出的输入与断言，不声称未给出的字节一致。

实现只标记 ByMsg 添加的普通 `ARGS_GET` 目标，并从所选物理候选携带的名称读取身份；
不改变选择匹配、ByTag 或其他明确排除范围。目标测试、workspace、Clippy 和格式检查
均通过，命令及版本见上文。Designer 的原生 BEFORE 快照未重跑；目前缺少精确生产提交
的 AFTER 对照，因此该对照证据仍待补充。
