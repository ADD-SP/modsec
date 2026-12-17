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

Paired BEFORE / exact-production-AFTER evidence is retained in
`verification/gaps/T2305-evidence/t2305-pairs/`; `AFTER-REPORT.md` documents
endpoint provenance, commands, raw ordered observations, normalized outputs,
assertions, versions and limitations. At PR head
`310a2d8089064cf3ad6893f50b26690f8c23d183`, all 200 scoped ByMsg message
snapshots matched the original unmodified v3.0.17 observations, compared with
125/200 at BEFORE; separate ByTag control remained unchanged at 20/50. Native
BEFORE data is explicitly reused, not freshly rerun. Historical fixture bytes
not specified by the public report and uninterrupted inode continuity are not
claimed. This is scoped evidence, not a broad compatibility claim.

## 中文摘要

范围仅为 `SecRuleUpdateTargetByMsg` 添加到 `ARGS_GET` 原目标的普通命名参数值：
保留原有规范化选择键，同时让 `MATCHED_VAR_NAME`/后续 TX 读回反映实际物理参数名。
公开反例为 PR #1091 评论 7802410229：`GET /orchard?CRATE=apricot`；原报告观察到
原生记录 `ARGS_GET:CRATE`，Rust 记录 `ARGS_GET:crate`，并影响后续规则匹配。原报告
未提供完整历史配置文件字节，本回归复现其明确给出的输入与断言，不声称未给出的字节一致。

实现只标记 ByMsg 添加的普通 `ARGS_GET` 目标，并从所选物理候选携带的名称读取身份；
不改变选择匹配、ByTag 或其他明确排除范围。目标测试、workspace、Clippy 和格式检查
均通过，命令及版本见上文。精确生产提交的配对观察、原始数据及局限见
`verification/gaps/T2305-evidence/t2305-pairs/AFTER-REPORT.md`：ByMsg 范围内
200/200 快照与原版 v3.0.17 的既有 BEFORE 原始记录相符（修复前 Rust 为125/200）；
ByTag 对照仍为20/50。原生 BEFORE 数据被明确复用而非重跑，因此不声称新的原生 AFTER
测量或广泛兼容性。
