# Raw `&ARGS` count with named exclusions

## English

- **Status:** Implemented and permanently tested; the observed behavior is bounded to native ModSecurity v3.0.17 in the local supplied environment.
- **Question and observed rule:** Does `&ARGS|!ARGS:apricot|!ARGS:guava` count remaining argument values or all `ARGS` entries? Native returns raw cardinality. On `apricot=orange&guava=melon&fig=kiwi&fig=lime`, the nine measured `&ARGS` count shapes (plain, one named exclusion, multiple, duplicate, and related named-exclusion variants) all reported `4`; the same complete list with two members reported `2`, one-member request reported `1`, and fresh absent request reported `0`. Repeating the full request returned `4`. `TX` value readbacks equaled each raw count; `&TX:key` readbacks were `1`, including stored zero, while fresh `&TX:apple` was `0`. Ordinary `ARGS|!ARGS:name` rules still filter the excluded value: the fixture's value-hit/miss controls agree with native observations.
- **Implementation boundary:** The generated parser still parses the original target text. The compiler recognizes only `&ARGS` followed by one or more nonempty `!ARGS:<key>` exclusions for raw collection count and lowers that count to the underlying `ARGS` family. This does not change ordinary non-count target resolution. Other mixed, malformed, custom-variable, and keyed-provider shapes remain outside this change. No custom selector/provider, global, logging, intervention, external, or transaction behavior is changed.
- **Shared physical inputs:** `verification/gaps/evidence/T-1622-raw-count/rules.conf` and `requests.tsv` are loaded/read verbatim by both clients. `summary.tsv` contains fixture control expectations. `native.cpp`, `native.tsv`, `rust.tsv`, and `native.stderr` preserve client sources and output. Native v3.0.17's raw data reports `LOAD 35`, all calls return `1`, and no intervention is configured. `summary.tsv` and the paired test assert counts, subsequent TX value/count reads, ordinary filtered-value controls, duplicates, empty values, one/multiple/absent keys, and fresh transactions. The native run's detailed rule output is retained as the raw oracle.
- **Before/after:** Before the implementation, loading the exact fixture in Rust stopped at line 6 with typed `Unsupported: unsupported count target` (not silently accepted). Afterward, Rust loads the same 35 rules and executes every shared request. The focused test asserts each of the nine count forms against the request's raw argument count, all nine value and TX-count readbacks, and ordinary value-rule control hits/misses. `rust.tsv` contains captured public-client messages; it is not a claim that implementation internals match native. Native `native.tsv` is the observed v3.0.17 record; `summary.tsv` gives its count and value/control summary.
- **Reproduction:** Native (Linux, `pkg-config modsecurity` 3.0.17; runtime `ModSecurity v3.0.17 (Linux)`):
  ```sh
  g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/T-1622-raw-count/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1622-native
  /tmp/t1622-native verification/gaps/evidence/T-1622-raw-count/rules.conf verification/gaps/evidence/T-1622-raw-count/requests.tsv
  ```
  Rust client is the permanent integration test, crate `modsec 0.1.0`:
  ```sh
  cargo test --locked -p modsec --test request_count named_argument_exclusions_count_raw_members_but_still_filter_values -- --nocapture
  ```
  Focused Rust tests also cover unsupported mixed/empty targets with typed errors. Full engineering checks are listed in the PR.
- **Limitations:** Only local synthetic GET/query arguments, native v3.0.17, the listed selector forms and the public Rust Engine API are measured. This is not a claim about bodies, XML/JSON argument sources, keyed counts, custom variables/providers, alternate phases, error behavior beyond the tested invalid shapes, other ModSecurity releases, or general compatibility. Native evidence came from the supplied fixture archive (SHA-256 `846390ef68a63481d63c03ed30bdaf6dcd60d09513544b51d4cc195c75d8961b`); it is not an independent review.

## 中文

- **状态：** 已实现并纳入永久测试；观测范围仅限本地提供环境中的 ModSecurity v3.0.17。
- **问题与实测：** `&ARGS|!ARGS:apricot|!ARGS:guava` 计算排除后的数量，还是所有 `ARGS` 项？原生实现返回原始集合基数。对于 `apricot=orange&guava=melon&fig=kiwi&fig=lime`，实测的九种 `&ARGS` 计数形式（无排除、单个/多个/重复排除及相关命名排除形式）均为 `4`；完整请求缩减到两项时为 `2`，单项时为 `1`，全新且无参数请求为 `0`；再次发送完整请求仍为 `4`。后续 `TX` 值读取等于原始计数；`&TX:key` 读取为 `1`，包括已存储的零值；全新事务的 `&TX:apple` 为 `0`。普通 `ARGS|!ARGS:name` 规则仍会过滤被排除的值；夹具中的值匹配/未匹配控制与原生观测一致。
- **实现边界：** 仍由生成解析器解析原始目标文本。编译器仅对 `&ARGS` 后跟一个或多个非空 `!ARGS:<key>` 排除项的情况，将计数目标降低为底层 `ARGS` 集合。普通非计数目标解析不变。其他混合、畸形、自定义变量及 keyed provider 形式不属于本改动范围。未更改自定义选择器/provider、全局变量、日志、干预、外部数据或事务行为。
- **共享物理输入：** 两端均直接使用 `verification/gaps/evidence/T-1622-raw-count/rules.conf` 与 `requests.tsv`；`summary.tsv` 保存夹具控制预期。`native.cpp`、`native.tsv`、`rust.tsv` 与 `native.stderr` 保存客户端源码及输出。原生 v3.0.17 报告 `LOAD 35`，所有阶段调用返回 `1`，未配置干预。摘要与配对测试覆盖计数、后续 TX 值/数量读取、普通值过滤控制、重复项、空值、单项/多项/缺失键和新事务。详细原生规则输出作为实测基准保留。
- **修复前后：** 修复前，Rust 加载同一夹具在第 6 行停止，并返回结构化 `Unsupported: unsupported count target`，没有静默接受。修复后，Rust 加载同样的 35 条规则并执行所有共享请求。定向测试逐项断言九种计数形式等于原始请求参数数，并检查九个值/TX-count 回读以及普通值规则控制命中/未命中。`rust.tsv` 是公开客户端消息输出；不声称内部实现细节与原生一致。`native.tsv` 为 v3.0.17 实测记录，`summary.tsv` 汇总其计数及控制结果。
- **复现命令：** 原生环境为 Linux，`pkg-config modsecurity` 3.0.17，运行时标识 `ModSecurity v3.0.17 (Linux)`：
  ```sh
  g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/T-1622-raw-count/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1622-native
  /tmp/t1622-native verification/gaps/evidence/T-1622-raw-count/rules.conf verification/gaps/evidence/T-1622-raw-count/requests.tsv
  ```
  Rust 客户端为永久集成测试，crate `modsec 0.1.0`：
  ```sh
  cargo test --locked -p modsec --test request_count named_argument_exclusions_count_raw_members_but_still_filter_values -- --nocapture
  ```
  定向 Rust 测试还覆盖带类型错误的混合/空目标拒绝。完整工程检查见 PR。
- **局限：** 实测仅限本地合成 GET/query 参数、原生 v3.0.17、所列目标形式及公开 Rust Engine API。不外推至请求体、XML/JSON 参数来源、keyed count、自定义变量/provider、其他阶段、已测畸形形态之外的错误行为、其他 ModSecurity 版本或整体兼容性。原生证据来自提供的夹具归档（SHA-256 `846390ef68a63481d63c03ed30bdaf6dcd60d09513544b51d4cc195c75d8961b`），不代表独立审查。
