# TX selected mixed-candidate predicate and action replay

## English

This is the author's paired conformance measurement for T-2057 / PR #1009, not independent verification or a general compatibility claim. It uses only finite synthetic ordinary fruit-label `pass,log` rules and public APIs. The report contains the exact full public source comments, source-built clients, fixtures, build/reproduction scripts, locked `Cargo.lock`, engine versions, raw ordered stdout/stderr, and normalized observations. It contains no executables.

### Revisions and method

- Pre-fix product: `9a5ce761285a5c3aaa784096008d2a3de7e8cc4e` (task common base).
- Post-fix product: `d8cae41c589cbabd4c8ca4abb543a5bda30a27cf`.
- Reference: installed unmodified ModSecurity v3.0.17, runtime and pkg-config versions recorded in `versions.txt`; official source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
- Both source-built clients load the same physical `.conf` file for each case and reuse the ruleset for three fresh transactions. They use local loopback addresses, `/local-fruit` or `/`, HTTP/1.1, connection, request-header, then request-body phase processing. No request headers or body bytes are supplied; no response stages, external traffic, or intervention queries.
- Public PR #988 comment 7790959431 and the exact original PR #981 comment 7782739259 were read via `read_discussion`, full bodies retained, and the exact original 5,640-byte fixture is preserved here. Rust and native consumers were compiled from source; native code is a temporary public-API client, not an archive binary.

### Results

Twenty-five fixtures and 75 fresh transactions per engine. Every fixture loaded; all post-fix ordered `(transaction, rule ID)` event sequences agree with native. Total observations are 413 pre-fix, 614 post-fix and 614 native. The post-fix joined data comparison still has 177 unequal records; event agreement is not conflated with metadata equality.

- Cited original: 50/50 ordered message/witness records fully agree, including all five selected-negated retained name/value records and later TX witnesses.
- Original controls: minimal, single, ordered, mixed-first, mixed-last and absent match native fully after repair. These include literal/wrong/equal/positive controls and three fresh transactions.
- New 12 three-candidate permutations use UGLI, CITRON and TANGELO with distinct equal/non-equal values, both `a,m,z` and reversed seed order, static `!@streq CITRON`, dynamic `!@streq %{REQUEST_METHOD}`, and setvar plus later ordinary TX witnesses. For the six `a,m,z` ordered inputs, all post-fix records fully agree with native. This confirms last qualifying candidate context for message and action readback, not just predicate event truth.
- For the six reversed seed-order variants, there are 27 retained-data differences per fixture, attributable to the existing sorted-versus-insertion candidate-order gap. This implementation did not alter storage order. They remain under `TX-SELECTED-CANDIDATE-ORDER-METADATA-001`.
- New absent and single controls agree fully; the all-equal positive control retains three metadata differences, tracked separately under `TX-SELECTED-POSITIVE-MULTI-MATCH-METADATA-001`.
- A fresh `phase_two.conf` seeds candidates in phase 1, then checks mixed negation, setvar and later TX witnesses in phase 2. It includes absent and deliberate positive-nonmatch controls and supplies no body bytes. All nine phase-2 message/witness observations agree after the fix. Pre-fix Rust also emits the absent-selector control three times, while native and post-fix emit none. The Rust regression verifies the phase-2 rules do not run in phase 1.

The change is bounded to ordinary pattern-selected TX string negation. Empty selected sets remain false. On a successful negated selection, candidate-dependent action/macro evaluation sees nonmatching candidates rather than the candidates equal to the positive operand. Message context uses the last qualifying candidate in the existing engine iteration order. Other selector families, candidate storage ordering, positive operator semantics, and foreign helpers are unchanged.

§6.4 scope assessment: no affected unsafe objects were identified. The production edit is safe Rust in `crates/modsec/src/evaluate.rs`; it adds/updates no `unsafe` block/function/impl, FFI contract, dependency, or unsafe-bearing interface, and its data-flow change does not touch such an object. No Safety-Agent result is claimed.

### Reproduction and limits

`reproduce.sh <repo-path>` checks out both fixed revisions into disposable shared clones, generates the fixtures, compiles Rust and C++ consumers from source, runs all cases against identical files, and writes raw/normalized results. `run.sh`, `generate.py`, `newcases.py`, `analyze.py`, all fixtures and `results/` are retained. The checked-in reproduction uses fresh per-revision target directories. Separately, `cargo clean -p modsec` was run in both revision target dirs, both consumers rebuilt from source, and all 25 fixtures rerun; `clean-repeat-summary.txt` retains that run. The normalized result from the fresh-target run and the package-clean repeat is byte-identical (SHA-256 in `clean-repeat-hashes.txt`). Commands and allowlisted version/path details are in `reproduce.sh`, `run.sh`, `versions.txt`, build logs and revision/lock/status records. No cache or environment dump is included.

Rust tests/build, Clippy, formatting, workspace, official/CRS suites and §6.4 Safety review are separate checks; this paired measurement does not claim them. Unmeasured behavior includes other selectors/operators, transformations/captures, explicit empty stored labels, malformed inputs, actual body data and response phases, audit/error equivalence, persistence, interventions and performance. Independent confirmation remains pending.

当前 §6.4 范围评估：未识别到受影响的 unsafe 对象。生产改动仅为 `crates/modsec/src/evaluate.rs` 中的安全 Rust；没有增改 `unsafe` 块/函数/impl、FFI 契约、依赖或带 unsafe 的接口，数据流改动也未触及这类对象。未宣称 Safety Agent 结论。

## 中文摘要

这是 T-2057 / PR #1009 作者进行的成对行为测量，不是独立复验或全面兼容性声明。仅使用有限的合成水果标签普通 `pass,log` 规则与公开 API。目录保存了完整公开评论、源码构建的消费者、夹具、重现脚本、锁定的 Cargo.lock、版本信息、原始有序 stdout/stderr 及规范化结果；不含可执行文件。

修复前版本为任务共同基线 `9a5ce761285a5c3aaa784096008d2a3de7e8cc4e`，修复后为 `d8cae41c589cbabd4c8ca4abb543a5bda30a27cf`，参照为未修改的已安装 ModSecurity v3.0.17。Rust 与原生消费者使用相同物理规则文件，每例复用规则集、运行三个全新事务，依次执行连接、请求头及请求体阶段；没有提供请求头或请求体字节，也没有外部流量、插桩或干预查询。

25 个夹具、每端各 75 个事务均成功加载。观察数为修复前 413、修复后 614、原版 614；修复后所有有序事务/规则 ID 事件序列与原版一致，但仍有 177 条已关联保留数据不同。引用的原始 5640 字节矩阵保持 50/50 全量观测一致。原有最小、单值、有序、混合及空选择控制均收敛。新增 12 个 UGLI/CITRON/TANGELO 三候选排列含静态、动态操作数、setvar 和后续 TX 见证；六个 `a,m,z` 顺序例的日志和动作读回完全一致。六个反向插入例仍各有 27 条顺序相关数据差异，未改动存储顺序。新增空选择与单值控制收敛；全等的正向多匹配仍有三条元数据差异，分别归入现有候选顺序和正向多匹配 Gap。额外 phase-2 夹具在 phase 1 初始化后运行请求体阶段（无请求体字节），覆盖混合否定、动作与后续见证、空选择和正向错误控制；修复后双方九条阶段二观测一致。修复前 Rust 对空选择控制额外发出三条事件，原版及修复后均不发出。

此改动仅针对普通模式选择 TX 字符串否定：无候选项仍为假；否定条件成功时，动作/宏上下文取满足否定条件的候选项，而不是与正向操作数相等的候选项。消息上下文取当前引擎既有候选迭代顺序中最后一个符合条件的候选项。不改变存储顺序、其他选择器、正向操作符语义或外部辅助函数。独立复验仍待完成。其他操作符、转换/捕获、显式空值、错误输入、实际请求体数据/响应阶段、审计日志、持久化、干预和性能均未测试。
