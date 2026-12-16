# T-1576 — plural matched-name macro in retained metadata

## Finding / 发现

The public Rust execution path expanded `MATCHED_VAR_NAME` and `MATCHED_VARS`, but did not recognize `MATCHED_VARS_NAMES` when constructing retained rule message metadata: an ordinary `msg`/`logdata` expression could fail at runtime with `InvalidMacro`. The fix resolves plural-name macro reads in retained metadata and reproduces the measured plural projection for explicit target unions, while preserving the scalar selection, candidate order, replay behavior, and other macro spelling/error behavior.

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

An expanded native public-API matrix distinguishes declared target order from header insertion order. With both targets matching, `X-Fruit-A|X-Fruit-B` yields direct `REQUEST_HEADERS:X-Fruit-B` but plural `REQUEST_HEADERS:X-Fruit-A`; reversing the target order yields direct A but plural B. Reversing header insertion does not change either result. `%{MATCHED_VARS}` remains `apple`; retained msg/logdata preserve both projections, and TX copies of the plural macro retain the plural name. With only A or only B matching, direct and plural names coincide; misses have no message and later direct macro readbacks are empty. For three distinct matching labels in declared Kiwi/Papaya/Mango order, the direct macros report Mango/mango while plural macros report Kiwi/kiwi; reversing the target list yields direct Kiwi/kiwi and plural Mango/mango. The native consumer copies all four macro results into TX and confirms the later SecAction sees empty direct macros but retained copied values. These measurements reject the earlier inference that plural always selects a particular label or follows header insertion order.

The public v3.0.17 source confirms these are separate contexts: `RuleWithOperator::updateMatchedVars` populates `m_variableMatchedVar(Name)` independently from `m_variableMatchedVars(Names)` (`src/rule_with_operator.cc`), and rule targets are represented as ordered selectors. Rust now derives plural name and value from the first successful explicit selector in declaration order, falling back to the existing collection candidate for non-union forms. For explicit unions the rule-local plural context is used by metadata and TX action expansion; it is cleared at the next rule boundary. Singular macros, candidate evaluation order, replay, and header storage are unchanged. This matches the supplied finite measurements and does not claim a universal native collection-order rule. `keyed_union_plural_readback_for_both_and_single_hits_in_both_target_orders` asserts direct/plural/value outputs, both retained fields, TX copy readback and one-hit controls in both target orders. It tests the measured split rather than a fixed label assumption.

Rust command: `cargo test -p modsec --test keyed_header_matched_name --locked`. `native_three_label_fixture_matches_public_plural_readback_controls` loads the exact same `triple-abc.conf` source as the native public C++ consumer (via `include_str!`), then checks fresh Rust transactions for both header insertion orders, both/one/no matches, absence and a repeated successful case against the C++ `triple-abc.raw` observables. The initial native fixture `T1576-native/keyed_union_consumer.cc`, `keyed_union.conf`, `keyed_union.raw` reproduces AB/BA with insertion permutations; additional native cases distinguish target reversal and three labels. Native source/config/raw outputs are retained under `T1576-native/target-order-matrix/`; the source-only archive SHA-256 is `18f115bd00ada74b29d093384d7c75df662b8b82f8e5a4539d039a0b2a103aa7`. Harnesses use only public ModSecurity/RulesSet/Transaction API, synthetic headers and fruit values, pass/log, and TX copies; no sockets or instrumentation. This does not claim a universal ordering rule beyond the tested explicit-target cases.

扩展的原版公开 API 矩阵区分了目标声明顺序与请求头插入顺序。两个目标均命中时，`X-Fruit-A|X-Fruit-B` 的直接结果为 `REQUEST_HEADERS:X-Fruit-B`，plural 为 A；反转目标顺序后直接为 A、plural 为 B。反转头插入顺序不改变结果。`MATCHED_VARS` 仍为 `apple`；保留 msg/logdata 同时记录两个投影，复制 plural 宏到 TX 后保持该名称。仅 A 或 B 命中时直接与 plural 一致；未命中无消息，后续直接宏为空。三标签用例也区分直接候选与 plural 投影。这些测量否定了“plural 永远选 A”或“跟随头插入顺序”的推断。

v3.0.17 公开源码确认这是两个独立上下文：`src/rule_with_operator.cc` 的 `RuleWithOperator::updateMatchedVars` 分别写入 `m_variableMatchedVar(Name)` 与 `m_variableMatchedVars(Names)`，规则目标则以有序 selector 表示。Rust 现按声明顺序从首个成功显式 selector 计算 plural 名称和值；非 union 情形保留既有候选回退。explicit union 的 rule-local plural context 用于 metadata 和 TX action expansion，并在下一条规则开始时清除。singular 宏、候选求值顺序、replay 与头存储均不变。该实现匹配有限实测，不声称原生集合投影具有普遍排序规律。永久回归断言两种目标顺序、直接/复数名称和值、保留字段、TX 复制以及单命中控制。

Rust 命令：`cargo test -p modsec --test keyed_header_matched_name --locked`。`native_three_label_fixture_matches_public_plural_readback_controls` 用 `include_str!` 加载与原生公开 C++ harness 完全相同的 `triple-abc.conf`，并针对两种头插入顺序、两种/一种/零命中、缺失请求头和重复成功事务核对原生 `triple-abc.raw` 可观察结果。原生初始夹具及补充用例覆盖 AB/BA、目标反转和三种不同标签；源文件、配置及输出位于 `T1576-native/target-order-matrix/`，作者侧 source-only archive SHA-256 为 `18f115bd00ada74b29d093384d7c75df662b8b82f8e5a4539d039a0b2a103aa7`。其中三标签 `Kiwi|Papaya|Mango` 实测 direct 名/值为 `X-Mango`/`mango`、plural 名/值为 `X-Kiwi`/`kiwi`；反转为 `Mango|Papaya|Kiwi` 时 direct 为 `X-Kiwi`/`kiwi`、plural 为 `X-Mango`/`mango`。所有四种宏均复制到 TX，下一条 SecAction 的直接宏为空而复制值仍保留。Native source 清单、环境、命令和原始数据均保存在上述目录。Harness 仅通过公开 ModSecurity/RulesSet/Transaction API 使用合成头、果实名和值、pass/log 与 TX 复制；无套接字或插桩。不对已测显式目标之外的普遍顺序作结论。

## Limits / 限制

No claim about general request-header selection/order, replay, responses, chains, other phases, keyed macro access, or universal collection ordering. Singular selection semantics are unchanged; plural projection changes only for the implemented contexts. The native evidence is participating author-side reference measurement, not an independent post-fix Rust-versus-native run. Focused Rust tests verify public behavior and error paths; they do not establish full v3.0.17 compatibility.

## 复现范围

Rust 公开执行路径原先未在保留规则消息元数据时解析 `MATCHED_VARS_NAMES`；普通 `msg`/`logdata` 可在运行时产生 `InvalidMacro`。修复补充该读取路径，并按实测显式目标 union 投影 plural 名称；保留 scalar 选择、候选顺序、重放及其他宏拼写和错误行为。最小触发条件是第一阶段匹配规则的保留 `msg` 或 `logdata` 包含 `%{MATCHED_VARS_NAMES}`。修复后 Rust 夹具保留 `TX:fruit_kiwi|TX:fruit_kiwi|pear`，后续动作的复制值为 `TX:fruit_nectarine`，直接匹配宏为空；未知宏仍报运行时错误。

原版 v3.0.17 的公开 C++ 对照见本目录：十二配置涵盖命中、未命中、缺失、空值及三种宏，配置均重复运行两次独立事务。实测命中时 plural=`TX:kiwi`、singular=`TX:papaya`、values=`pear`，均保留于 msg 和 logdata；后续动作中直接宏为空，复制到 TX.apricot 的值保留。plural 是单个名称而非拼接列表。此结果不构成通用首/末项或顺序规则。Rust 正式夹具使用正则目标，与原生多显式选择器夹具不同，不声称两端候选选择相同。

命令、配置、原始来源及精确限制如上；所有输入仅为合成水果标签、pass/log 与普通读取，没有外部流量、策略、过滤、干预或插桩。该证据是参与测量而非独立复验。
