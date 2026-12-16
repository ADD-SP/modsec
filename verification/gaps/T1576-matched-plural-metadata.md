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

An added paired case exposed an unresolved difference rather than confirming equivalence. In the unchanged native v3.0.17 public API, with two named request-header targets (`X-Fruit-A|X-Fruit-B`) both `apple`, direct `%{MATCHED_VAR_NAME}` is `REQUEST_HEADERS:X-Fruit-B`, but plural `%{MATCHED_VARS_NAMES}` is `REQUEST_HEADERS:X-Fruit-A`; `%{MATCHED_VARS}` is `apple`. This holds with reversed target order. The retained msg and logdata preserve the direct/plural distinction, and later TX copy readback is `REQUEST_HEADERS:X-Fruit-A`. With only A matching (B=`pear`), all are A and `apple`, and the copied value is A. Rust currently reports B for both direct and plural names when both hit, and copies B. The Rust regression `keyed_union_plural_readback_for_both_and_single_hits_in_both_target_orders` currently records Rust behavior and passes; it does not assert native equivalence. This is an open semantic gap requiring a targeted fix; no selection/order change is proposed by the measurement.

Rust command: `cargo test -p modsec --test keyed_header_matched_name --locked`. Native fixture: `T1576-native/keyed_union_consumer.cc`, `keyed_union.conf`, `keyed_union.raw`; build with `c++ -std=c++17 -Wall -Wextra verification/gaps/T1576-native/keyed_union_consumer.cc -o /tmp/t1576-keyed $(pkg-config --cflags --libs modsecurity)`, run `/tmp/t1576-keyed verification/gaps/T1576-native/keyed_union.conf`. It reports runtime ModSecurity v3.0.17 and load=2; all four combinations continue and retain the messages shown in raw output. The C++ harness uses only public ModSecurity/RulesSet/Transaction API, loopback-valued transaction metadata (no sockets), synthetic headers, pass/log and TX copy/readback. This paired observation does not change or assert general header selection/order behavior.

新增 Rust/原版 C++ 配对用例揭示尚未解决的差异，而非等价。在未修改的 v3.0.17 公开 API 中，两个带名称请求头目标（`X-Fruit-A|X-Fruit-B`）均为 `apple` 时，直接 `%{MATCHED_VAR_NAME}` 为 `REQUEST_HEADERS:X-Fruit-B`，复数 `%{MATCHED_VARS_NAMES}` 为 `REQUEST_HEADERS:X-Fruit-A`，`%{MATCHED_VARS}` 为 `apple`；反转目标顺序仍如此。保留 msg 和 logdata 均呈现直接/复数差别，后续 TX 复制读回为 `REQUEST_HEADERS:X-Fruit-A`。仅 A 命中（B=`pear`）时，名称和值均为 A/`apple`，复制值为 A。Rust 当前两个目标均命中时直接与复数名称都报告 B，复制 B。永久 Rust 测试 `keyed_union_plural_readback_for_both_and_single_hits_in_both_target_orders` 记录当前 Rust 行为并通过，不宣称与原生一致。这是待修复语义差异；测量本身不建议改变选择/顺序。

Rust 命令：`cargo test -p modsec --test keyed_header_matched_name --locked`。原生夹具：`T1576-native/keyed_union_consumer.cc`、`keyed_union.conf`、`keyed_union.raw`；编译 `c++ -std=c++17 -Wall -Wextra verification/gaps/T1576-native/keyed_union_consumer.cc -o /tmp/t1576-keyed $(pkg-config --cflags --libs modsecurity)`，运行 `/tmp/t1576-keyed verification/gaps/T1576-native/keyed_union.conf`。输出确认 v3.0.17、load=2，四种组合均继续并保留上述消息。C++ harness 仅用公开 ModSecurity/RulesSet/Transaction API、无套接字的本地回环事务字段、合成请求头、pass/log 和 TX 复制读回。此配对测量不推导通用头选择或顺序规则。

## Limits / 限制

No claim about header order, general selection, replay, responses, chains, other phases, keyed access, or universal macro context. No change to direct-vs-plural selection semantics. The native evidence is a paired reference measurement, not an independent post-fix Rust-versus-native run. The focused Rust tests verify the public behavior and error path; they do not establish full v3.0.17 compatibility.

## 复现范围

Rust 公开执行路径原先未在保留规则消息元数据时解析 `MATCHED_VARS_NAMES`；普通 `msg`/`logdata` 可在运行时产生 `InvalidMacro`。修复只补充该读取路径，不改变候选选择、顺序、重放或其他宏的拼写及错误行为。最小触发条件是第一阶段匹配规则的保留 `msg` 或 `logdata` 包含 `%{MATCHED_VARS_NAMES}`。修复后 Rust 夹具保留 `TX:fruit_kiwi|TX:fruit_kiwi|pear`，后续动作的复制值为 `TX:fruit_nectarine`，直接匹配宏为空；未知宏仍报运行时错误。

原版 v3.0.17 的公开 C++ 对照见本目录：十二配置涵盖命中、未命中、缺失、空值及三种宏，配置均重复运行两次独立事务。实测命中时 plural=`TX:kiwi`、singular=`TX:papaya`、values=`pear`，均保留于 msg 和 logdata；后续动作中直接宏为空，复制到 TX.apricot 的值保留。plural 是单个名称而非拼接列表。此结果不构成通用首/末项或顺序规则。Rust 正式夹具使用正则目标，与原生多显式选择器夹具不同，不声称两端候选选择相同。

命令、配置、原始来源及精确限制如上；所有输入仅为合成水果标签、pass/log 与普通读取，没有外部流量、策略、过滤、干预或插桩。该证据是参与测量而非独立复验。
