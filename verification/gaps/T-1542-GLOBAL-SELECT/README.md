# T-1542: TX-expanded GLOBAL selection / TX 扩展的 GLOBAL 选择

## Scope / 范围

This is a focused, offline synthetic-label comparison for the same physical rule and method files. It does not establish general compatibility, case-sensitive namespace bytes, persistence backend behavior, concurrency, or arbitrary macro support. All rules use simple pass/log actions and fruit labels only. No network traffic or instrumentation was used.

本报告仅针对相同物理规则文件和方法输入进行离线合成标签对照，不证明一般兼容性、大小写敏感的命名空间字节语义、持久化后端行为、并发或任意宏支持。规则仅使用简单 pass/log 动作及果实名；未发起网络流量或使用插桩。

## Inputs and source / 输入与源码

Shared inputs are `sequence.conf`/`methods.txt`, `empty-sequence.conf`/`empty-methods.txt`, and `literal-sequence.conf`/`literal-methods.txt` at this directory. `native/` retains the participating designer's C++ public-API client (`native.cpp`), exact copies of the fixtures and raw outputs, build script, environment record, and malformed-control inputs/results. The Rust integration test loads the shared root fixtures with `include_str!` and the same method sequence. The native bundle is retained as evidence artifact `898b2538-274c-4d2a-b46e-0dcfc4a49f67` (SHA-256 `a2e3dc0b642cc123567def055ab7b6389cadc2479dbcc5e4db55ac477a93b02c`).

共享输入为本目录的 `sequence.conf`/`methods.txt`、`empty-sequence.conf`/`empty-methods.txt` 和 `literal-sequence.conf`/`literal-methods.txt`。`native/` 保存参与设计者的 C++ 公共 API 客户端、输入副本、原始输出、构建脚本、环境记录及格式错误控制用例。Rust 集成测试通过 `include_str!` 载入相同规则并使用同一方法顺序。原生测量包作为证据 artifact `898b2538-274c-4d2a-b46e-0dcfc4a49f67` 保留（SHA-256 `a2e3dc0b642cc123567def055ab7b6389cadc2479dbcc5e4db55ac477a93b02c`）。

## Reproduction / 复现

Native: unmodified installed ModSecurity **v3.0.17**, public C++ `RulesSet`/`Transaction` API. `native/environment.txt` records pkg-config, compiler, source/library provenance and components. In the supplied `kon-modsec:swarm-v2` image, extract the evidence bundle and run `./run.sh`; a focused invocation is `./native sequence.conf methods.txt`. Native source/build command are `native/native.cpp` and `native/run.sh`.

Rust: on the repository revision containing this report, run:

```sh
cargo test --locked -p modsec --test global_dynamic_bucket native_measured_shared_rule_files_match_fruit_readback_sequences
```

原生端使用未经修改的已安装 **v3.0.17**，通过公开 C++ `RulesSet`/`Transaction` API 执行。`native/environment.txt` 记录 pkg-config、编译器、源码/库来源和组件。在给定镜像内解包证据包并运行 `./run.sh`；单项可运行 `./native sequence.conf methods.txt`。Rust 端在含本报告的仓库版本运行上方命令。

## Observed results / 实测结果

Each native invocation loads one ruleset once and creates a fresh transaction for each method. Native accepted the three shared rule files (11, 12, and 18 rules); every tested request-header call returned `1`. Rust loaded the same files and each transaction returned `Outcome::Continue`. Later scalar/message readback values, in transaction order, were:

| Fixture / 输入 | Native v3.0.17 | Rust Engine |
|---|---|---|
| `sequence.conf` | `empty, empty, apple, apple, empty, pear, pear, apple, empty, empty, pear, empty, empty, empty, pear, empty` | same |
| `empty-sequence.conf` | `apple, plum, plum, plum, plum, apple` | same |
| `literal-sequence.conf` | `apple, apple, peach, peach, peach, apricot, apricot, peach, empty` | same |

Native accepted ordinary missing `%{TX.absent}` in `initcol:global=%{TX.bucket}` and treated empty/missing expansion as the empty GLOBAL namespace. After writing `plum` there, later missing, explicit-empty-expansion, and skipped-initcol transactions read `plum`; an empty initial read alone would have concealed this behavior. The first fixture observes cross-transaction write/read, orchard/berry distinction, switch-back, orchard removal without removing berry, and selection omission. The literal controls show computed `orchard` read through literal `global=orchard`, and computed `fruit-orchard` read through that literal prefix key; these distinguish expansion from literal macro-text keys. The native build aliases `Orchard` and `orchard`, so no case-sensitive namespace conclusion is drawn.

每次原生调用加载一次规则集，并为每个方法创建新事务。原生端接受三个共享规则文件（分别 11、12、18 条规则），所有请求头阶段调用均返回 `1`；Rust 对同一文件加载成功且事务均返回 `Outcome::Continue`。后续标量/消息读回值如表，双方完全一致。原生普通缺失宏 `%{TX.absent}` 被接受并将缺失/空扩展映射至空 GLOBAL 命名空间；在那里写入 `plum` 后，后续缺失、显式空扩展及跳过 initcol 的事务均能读取 `plum`。仅观察最初空值会遗漏这一点。首个输入覆盖跨事务读写、orchard/berry 区分、切回、删除 orchard 而保留 berry，以及省略选择；字面控制证明计算标签与相应字面标签互读，区分宏扩展与字面宏文本。原生构建中 `Orchard` 与 `orchard` 别名，因此不据此推断大小写敏感语义。

## Load/error controls / 加载及错误控制

Native `RulesSet::load` rejects `initcol:global=`, bare `initcol:global`, unterminated macro, empty macro reference, and `setvar:TX.` missing an RHS member; raw return/error output is retained under `native/`. A bare `setvar:TX.bucket=` is also rejected, while `setvar:TX.bucket=%{TX.absent}` is accepted as an explicit empty expansion. These distinguish malformed syntax from valid absent-value expansion. Rust permanent controls assert the empty literal is a typed `LoadError` and missing expansion executes against empty GLOBAL scope. Exact malformed native fixtures and raw results are available under `native/`.

原生 `RulesSet::load` 拒绝 `initcol:global=`、不带等号的 `initcol:global`、未闭合宏、空宏引用及缺少成员名的 `setvar:TX.`；原始返回码与错误输出保存在 `native/`。裸 `setvar:TX.bucket=` 也被拒绝，而 `setvar:TX.bucket=%{TX.absent}` 作为显式空扩展被接受。这区分格式错误和合法缺失值扩展。Rust 永久测试断言空字面值产生强类型 `LoadError`，并验证缺失扩展访问空 GLOBAL 作用域。原生格式错误输入和原始结果均保留于 `native/`。

## Limits / 局限

Native measurement was performed by the participating Designer, not an independent verifier. This report and author-side Rust run are self-test, not independent verification. Results apply only to these synthetic fixtures, package/build, and transaction sequences. They do not measure byte values outside UTF-8 namespace strings, arbitrary/malformed runtime macro combinations, concurrent calls, expiry, other collection types, real persistence, or all initcol placements. No real-world labels or data, sessions, identity/IP/user keys, credentials, policy/interventions, security/adversarial cases, live traffic, production libmodsecurity integration, or instrumentation were involved. Do not generalize beyond the listed observations.

原生实测由参与设计者完成，并非独立验证者。本报告和作者 Rust 测试属于自测，不是独立复验。结论仅适用于这些合成夹具、指定软件包/构建及事务序列；未测非 UTF-8 命名空间字节、任意或运行时格式错误宏组合、并发、过期、其他集合、真实持久化或所有 initcol 放置位置。未涉及真实标签或数据、会话、身份/IP/用户键、凭据、策略/干预、安全/对抗场景、在线流量、生产 libmodsecurity 集成或插桩。不得超出列出的观察范围作概括。
