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

The initial `keyed_union.conf` declares a fixed `X-Fruit-A|X-Fruit-B` target union; the raw `reverse` flag reverses only header insertion order. Its raw log therefore proves plural A and direct B for the fixed AB target list under either header insertion order; it does not prove invariance under target permutation. The separate `target-order-matrix/union-ba.conf` actually declares B|A and records direct A, plural B when both match. Thus the two-label observations follow distinct scalar and plural contexts, with plural equal to the first successful declared selector in these fixtures. The three-label fixtures additionally show direct and plural projections can differ (Kiwi/Papaya/Mango yields direct Mango and plural Kiwi; reversing the declared order reverses those results). These are finite observations, not a universal lexical or target-order theorem.

The unchanged v3.0.17 public source (`src/rule_with_operator.cc`) populates scalar matched-name/value fields separately from plural matched-name/value collections. `src/anchored_set_variable.h` defines the plural collection as a case-insensitive `unordered_multimap` using a lowercase-byte-sum hash, and `src/anchored_set_variable.cc` resolves by iterating that map and prepending entries; `src/run_time_string.cc` consumes the first projected item. Consequently plural selection is an implementation-specific dictionary iteration result, not a scalar alias, a joined list, or a portable sorted order. Rust now uses the existing host-side C++ index-projection helper on the complete successful matched names, then obtains name and value from the same paired entry. It does not use target order, lexical minimum, or header insertion order to choose the plural context. A failed projection yields no plural match rather than a convenient selector-order or arbitrary-value fallback. The helper links only the host C++ standard library, not libmodsecurity. Scalar candidate traversal, selector order, TX candidate replay, and message/action lifecycle are unchanged.

`keyed_union_plural_readback_for_both_and_single_hits_in_both_target_orders` checks both target permutations, both header insertion permutations, direct and plural message/logdata, copied TX readback, and single-hit A/B controls. Its strengthened paired-value case uses apple for A and banana for B, so direct and plural name/value pairs are independently observable. The retained `keyed_union.raw` measures fixed A|B with both header insertion permutations; broader finite target-permutation observations remain in `target-order-matrix/`. Rust projects all successful names through the existing collection-index helper and keeps each selected name/value pair attached; it does not independently sort values or let selector text order choose the plural result. The resulting order is the helper’s resolved dictionary order, whose first entry is consumed. If that projection cannot be resolved, no plural match is exposed; no selector-order or arbitrary-first-value fallback is used. Scalar candidate selection and TX replay are unchanged. `keyed_union_plural_value_and_name_projection_are_independent_of_scalar_match` exercises three distinct candidate labels. `native_three_label_fixture_matches_public_plural_readback_controls` consumes the exact shared `triple-abc.conf` and checks fresh transactions for both header orders, multiple/single/no hits, absence, and repeated success. These finite synthetic controls do not establish a universal collection ordering.

该原生公开 API 夹具 `keyed_union.conf` 固定声明 `X-Fruit-A|X-Fruit-B`；raw 中的 `reverse` 仅反转请求头插入顺序。因此它只证明固定 AB 目标列表在两种头插入顺序下 direct=B、plural=A，并不证明反转目标列表后仍为 A。独立的 `target-order-matrix/union-ba.conf` 实际声明 B|A；两者均命中时 raw 记录 direct=A、plural=B。故这两标签用例显示标量与复数上下文不同，有限夹具中 plural 为首个成功声明目标。三标签夹具也显示两种投影可不同：Kiwi/Papaya/Mango 得到 direct Mango、plural Kiwi，反转声明顺序后两者也反转。这些是有限观测，不构成通用字典序或目标顺序定律。

未修改的 v3.0.17 公开源码（`src/rule_with_operator.cc`）分别填充 scalar 匹配名称/值字段和 plural 名称/值集合。`src/anchored_set_variable.h` 将 plural 集合实现为大小写不敏感的 `unordered_multimap`，哈希为小写字节和；`src/anchored_set_variable.cc` 遍历映射并将条目插入结果向量首部；`src/run_time_string.cc` 消费投影首项。因此 plural 选择是实现相关的字典迭代结果，不是 scalar 别名、拼接列表或可移植排序。Rust 现在将全部成功匹配名称送入既有 host-side C++ 索引投影 helper，并从相同配对项读取名称和值；不按目标声明顺序、字典序最小值或请求头插入顺序选 plural。helper 仅链接 host C++ 标准库，不链接 libmodsecurity。标量候选遍历、selector 顺序、TX 候选重放及消息/动作生命周期均未改变。

`keyed_union_plural_readback_for_both_and_single_hits_in_both_target_orders` 覆盖两种目标排列、两种头插入排列、direct/plural 的 msg/logdata、TX 复制回读及 A/B 单命中控制。强化后的配对值用例令 A 为 apple、B 为 banana，因此 direct 和 plural 名称/值配对均可分别观察。保留的 `keyed_union.raw` 测量固定 A|B 目标列表及两种头插入排列；更多有限目标排列观测见 `target-order-matrix/`。Rust 将全部成功匹配名称交给既有 collection-index 投影，并保留每个选中名称和值的配对，避免 selector 文本顺序决定 plural 回读。若投影无法解析，则不暴露 plural 匹配；不使用 selector 顺序或任意首值回退。scalar 候选选择和 TX 重放未改变。`keyed_union_plural_value_and_name_projection_are_independent_of_scalar_match` 检查三个不同候选标签；`native_three_label_fixture_matches_public_plural_readback_controls` 读取完全相同的 `triple-abc.conf`，覆盖两种头顺序、多命中/单命中/未命中、缺失及重复成功。这些有限合成控制不构成通用集合排序结论。

## Limits / 限制

No claim about general request-header selection/order, replay, responses, chains, other phases, keyed macro access, or universal collection ordering. Singular selection semantics are unchanged; plural projection changes only for the implemented contexts. The native evidence is participating author-side reference measurement, not an independent post-fix Rust-versus-native run. Focused Rust tests verify public behavior and error paths; they do not establish full v3.0.17 compatibility.

## 复现范围

Rust 公开执行路径原先未在保留规则消息元数据时解析 `MATCHED_VARS_NAMES`；普通 `msg`/`logdata` 可在运行时产生 `InvalidMacro`。修复补充该读取路径，并按实测显式目标 union 投影 plural 名称；保留 scalar 选择、候选顺序、重放及其他宏拼写和错误行为。最小触发条件是第一阶段匹配规则的保留 `msg` 或 `logdata` 包含 `%{MATCHED_VARS_NAMES}`。修复后 Rust 夹具保留 `TX:fruit_kiwi|TX:fruit_kiwi|pear`，后续动作的复制值为 `TX:fruit_nectarine`，直接匹配宏为空；未知宏仍报运行时错误。

原版 v3.0.17 的公开 C++ 对照见本目录：十二配置涵盖命中、未命中、缺失、空值及三种宏，配置均重复运行两次独立事务。实测命中时 plural=`TX:kiwi`、singular=`TX:papaya`、values=`pear`，均保留于 msg 和 logdata；后续动作中直接宏为空，复制到 TX.apricot 的值保留。plural 是单个名称而非拼接列表。此结果不构成通用首/末项或顺序规则。Rust 正式夹具使用正则目标，与原生多显式选择器夹具不同，不声称两端候选选择相同。

命令、配置、原始来源及精确限制如上；所有输入仅为合成水果标签、pass/log 与普通读取，没有外部流量、策略、过滤、干预或插桩。该证据是参与测量而非独立复验。
