# T-1576 — plural matched-name macro in retained metadata

## Finding / 发现

The public Rust execution path expanded `MATCHED_VAR_NAME` and `MATCHED_VARS`, but did not recognize `MATCHED_VARS_NAMES` when constructing retained rule message metadata: an ordinary `msg`/`logdata` expression could fail at runtime with `InvalidMacro`. The fix resolves plural-name macro reads in the same retained-message context and deliberately leaves selection, ordering, replay, and other macro spelling/error behavior unchanged.

Rust public fixture: [`T1576-native/rust_public.rs`](T1576-native/rust_public.rs). Before the fix this fixture's matching rule failed at runtime on the plural expression; after, the matching retained msg and logdata are `TX:fruit_kiwi|TX:fruit_kiwi|pear`, and the later action reads `later=;copy=TX:fruit_nectarine`. The latter is a causal TX readback; direct matched macros have no later-match value. Miss produces no message. An unknown macro still returns a runtime error. Rust's regex target fixture is not the native explicit-selector multi-candidate fixture, so no claim of identical candidate selection is made.

## Minimum and measured effects / 最小反例与实测效果

The minimum trigger is a phase-1 matching rule whose retained `msg` or `logdata` contains `%{MATCHED_VARS_NAMES}`. The original observable effect was runtime `InvalidMacro` instead of retained metadata. The native baseline's exact ordinary-label fixture is included under [`T1576-native/`](T1576-native/); it is an unchanged public C++ consumer and twelve configs. It measures `MATCHED_VARS_NAMES`, `MATCHED_VAR_NAME`, and `MATCHED_VARS` separately, with match, miss, absence and empty controls; each configuration runs twice with fresh transactions.

Native v3.0.17 observed: matching plural metadata is `TX:kiwi`, singular metadata `TX:papaya`, and matched value metadata `pear`; each is retained in both msg and logdata. A later action has empty direct macros, while its copied `TX.apricot` is respectively `TX:kiwi`, `TX:papaya`, or `pear`. Miss/absence/empty later readbacks are empty. The plural result is one selected name, not a joined list. This does not establish a general first/last rule, ordering guarantee, or selection behavior; no such behavior is changed. Rust's included fixture tests matching, miss, subsequent copied TX, retention, and invalid macro error preservation, but uses a regex target and is not asserted as an identical candidate-selection experiment.

## Reproduction / 复现

Native environment/configuration: see `T1576-native/environment.txt`, all `*.conf`, `consumer.cc`, raw output files and native `README.md` in the supplied source archive. Local unchanged ModSecurity is v3.0.17; no network or sockets. Native command (from repository root, after copying fixture directory to `/tmp/t1576-several`):

```sh
c++ -std=c++17 -Wall -Wextra /tmp/t1576-several/consumer.cc -o /tmp/t1576-several/consumer $(pkg-config --cflags --libs modsecurity)
/tmp/t1576-several/consumer /tmp/t1576-several/*.conf
```

Rust command:

```sh
cargo test -p modsec --test matched_vars_names_message
```

Inputs use only synthetic fruit TX assignments, pass/log and ordinary readbacks; no policy, filters, intervention, external requests, instrumentation, or adversarial/security test. Native report artifact SHA-256: `abe5957e2f5abf7a9062f2395a265969f4dd16876351645f410895d9fc0e289b`. It is participating measurement, not independent verification.

## Combined keyed-target interaction / 带键目标组合交互

An added public Rust API regression combines two named keyed request-header targets (`X-Fruit-A|X-Fruit-B`) with plural retained-metadata expansion. When both headers are `apple`, direct `%{MATCHED_VAR_NAME}`, plural `%{MATCHED_VARS_NAMES}`, and `%{MATCHED_VARS}` are observed as `REQUEST_HEADERS:X-Fruit-B`, `REQUEST_HEADERS:X-Fruit-B`, and `apple`; reversing target order produces `X-Fruit-A` for both names. Both `msg` and `logdata` retain the triple. A later same-phase `SecAction` and `SecRule TX:copy` read the copied plural name. With only A matching (B=`pear`), both target orders read A and `apple`; the nonmatching B is excluded. Test: `keyed_union_plural_readback_for_both_and_single_hits_in_both_target_orders` in `crates/modsec/tests/keyed_header_matched_name.rs`.

Command: `cargo test -p modsec --test keyed_header_matched_name --locked`. Synthetic headers, pass/log, TX copy and readback only. This is a Rust public API observation only: the existing native C++ consumer/configs above use explicit TX selectors, not keyed header unions; no native-equivalence claim is made for this combination. This does not assert a general selection/order rule. Direct and plural macros identify the same header only in this measured fixture, not necessarily universally.

新增 Rust 公开 API 回归将两个带名称的请求头目标（`X-Fruit-A|X-Fruit-B`）与保留元数据复数宏展开组合。两个头均为 `apple` 时，直接宏、复数名称宏和值宏观测为 `REQUEST_HEADERS:X-Fruit-B`、`REQUEST_HEADERS:X-Fruit-B`、`apple`；反转目标顺序后名称均为 `X-Fruit-A`。msg 与 logdata 均保留此三元组。后续同阶段 SecAction 和 SecRule TX:copy 读取复制的复数名称。仅 A 命中（B=`pear`）时，两种目标顺序均读取 A 和 `apple`，排除未命中的 B。测试：`crates/modsec/tests/keyed_header_matched_name.rs` 中的 `keyed_union_plural_readback_for_both_and_single_hits_in_both_target_orders`。

命令：`cargo test -p modsec --test keyed_header_matched_name --locked`。仅合成请求头、pass/log、TX 复制和读回。此处仅测 Rust 公开 API：上文原版 C++ consumer/config 使用显式 TX 选择器，没有测试带键请求头并集；不声称此组合与原生等价。本测试不推导通用选择或顺序规则。直接宏和复数宏只在此测量夹具指向相同头，不主张二者普遍相同。

## Limits / 限制

No claim about header order, general selection, replay, responses, chains, other phases, keyed access, or universal macro context. No change to direct-vs-plural selection semantics. The native evidence is a paired reference measurement, not an independent post-fix Rust-versus-native run. The focused Rust tests verify the public behavior and error path; they do not establish full v3.0.17 compatibility.

## 复现范围

Rust 公开执行路径原先未在保留规则消息元数据时解析 `MATCHED_VARS_NAMES`；普通 `msg`/`logdata` 可在运行时产生 `InvalidMacro`。修复只补充该读取路径，不改变候选选择、顺序、重放或其他宏的拼写及错误行为。最小触发条件是第一阶段匹配规则的保留 `msg` 或 `logdata` 包含 `%{MATCHED_VARS_NAMES}`。修复后 Rust 夹具保留 `TX:fruit_kiwi|TX:fruit_kiwi|pear`，后续动作的复制值为 `TX:fruit_nectarine`，直接匹配宏为空；未知宏仍报运行时错误。

原版 v3.0.17 的公开 C++ 对照见本目录：十二配置涵盖命中、未命中、缺失、空值及三种宏，配置均重复运行两次独立事务。实测命中时 plural=`TX:kiwi`、singular=`TX:papaya`、values=`pear`，均保留于 msg 和 logdata；后续动作中直接宏为空，复制到 TX.apricot 的值保留。plural 是单个名称而非拼接列表。此结果不构成通用首/末项或顺序规则。Rust 正式夹具使用正则目标，与原生多显式选择器夹具不同，不声称两端候选选择相同。

命令、配置、原始来源及精确限制如上；所有输入仅为合成水果标签、pass/log 与普通读取，没有外部流量、策略、过滤、干预或插桩。该证据是参与测量而非独立复验。
