# Staged public Engine executor

## English

`execute.py` connects `adapt.stage` records to the existing public Rust stage
bridge and evaluates original assertion predicates. It is verification-only;
no production code, dependencies, unsafe contracts, or official expectations
are changed. A selected record runs `Engine.load`, transaction creation, and
request headers/body, response headers/body, and logging in order. This is an
incremental executor, **not completion of the 198-file suite**.

### Reproduce

```sh
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/execute.py \
  /opt/modsecurity-3.0.17/test/test-cases/regression \
  --execute 'misc.json#1' \
  --bridge target/debug/modsec-reference-regression-replay \
  --output /tmp/regression-evidence
python3 -m unittest discover -s verification/modsecurity-regression -p 'test_*.py'
cargo test -p modsec-reference-regression-replay --locked
```

The output directory must not exist. IDs are the existing one-based staged IDs
(`misc.json#1` corresponds to the upstream zero-based `misc:0`). Every staged
case remains in `results.jsonl`, in source/ordinal order. Unselected records,
case-shape failures, disabled cases and unsupported conditions/effects are
explicitly held. File read/parse failures retain unresolved denominators in
`manifest.json`; no zero-completion claim is inferred from them. Exit 0 means
no process fault or failed *scored* assertion, **not suite success**: holds
remain holds. Exit 1 denotes a scored failed assertion; exit 2 denotes missing
selection, empty inventory or a harness/process fault.

The manifest binds the checkout SHA, exact bridge hash, public-client source
hashes, lockfile hash, Rust/Python/platform, inherited Cargo/Rust environment,
source archive pin, PCRE2 version and matcher build command. Selected original
JSON bytes, executed rule text, prelude, hex frame, raw stdout/stderr and exact
predicate subjects are retained; public client sources are copied. Reproduction
also needs the pinned offline image and repository at the recorded SHA.

### Semantics and evidence

* Rules remain in original order, joined with LF as upstream does. The upstream
  `SecDebugLogLevel 9` prelude is explicit. One Engine load combines prelude and
  rules; equivalence is limited to the admitted ordinary directive subset.
* Request and response headers remain ordered pairs, including duplicate names.
  Bodies use upstream per-chunk C-string truncation and concatenation. Missing
  method/URI/version/protocol/connection fields receive upstream empty/zero
  defaults. No HTTP is sent.
* The bridge invokes all five phases, even after interventions, unless an actual
  execution error stops the sequence. Load/phase failures retain diagnostics,
  attempted/completed/skipped stages. Only complete execution scores HTTP status,
  initialized to the upstream runner's 200 and updated by actual interventions.
* Native `processConnection` / `processURI` are represented through `Request`,
  not separate return observations. The original bridge preattaches response
  status; request-stage interventions need upstream host status feedback, so
  those cases are held and checks invalidated rather than silently accepted.
* Original debug/error/audit predicates use the unchanged local PCRE2 helper,
  built into the evidence directory (not an unknown cached `/tmp` executable).
  Debug events come from the public bounded Observer API. Both exact subject
  and `predicate_outcome` (passed/failed) survive. **Any nonempty debug predicate
  remains held**, even if it matches, because the bounded stream is not the
  complete native CustomDebugLog contract. Empty debug predicates match any
  stream. Empty error predicates likewise match any stream; empty audit
  predicates are upstream no-ops. Their success does not mean logs were empty.
  Nonempty error/audit predicates, parser-error branches and unknown assertions
  remain held. Original expected objects are never rewritten.
* `misc.json#1` executes all five phases, observes HTTP 200 (assertion passes),
  and its original debug regex actually returns false on the retained public
  stream (`predicate_outcome=failed`). The overall case is **held**, not passed
  or compatible: missing diagnostic coverage is an adapter/API observation
  limitation, not proof of a rule-evaluation engine gap. No native/reference
  behavior is guessed or simulated. No cross-engine comparison is claimed.
* Inert admission is intentionally narrow (ordinary SecRuleEngine and bounded
  SecRule method/header/TX string comparisons and local actions). Includes,
  hooks, persistence, file effects, external resources, hostname, numeric HTTP
  version lexical projection and other unknown controls are held by ID. This
  is not a general SecLang sandbox. Only explicitly selected records execute.

Tests include real public Engine passing and deliberately wrong expected-status
controls, phase-three execution, early-intervention holds, load rejection,
process faults, duplicate header projection, body boundaries, invalid predicate
and unknown-field holds, immutable expectations and an end-to-end CLI report.
The ordinary upstream test reads its unaltered offline fixture; no other
upstream cases are executed automatically.

No added/modified/indirectly affected unsafe or FFI contracts were identified:
all Rust changes are a safe observer and opt-in verification output. Existing
Engine native dependencies are unchanged, and the unchanged C++ regex helper
links PCRE2 only, not libmodsecurity. No dependency additions or lockfile changes.

## 中文

`execute.py` 将 `adapt.stage` 的记录连接到现有公开 Rust 阶段桥接程序，并求值
原始断言。仅修改验证工具，不修改生产代码、依赖、unsafe 契约或官方预期。
选中的记录真实调用 `Engine.load`，创建事务，依次执行请求头、请求体、响应头、
响应体和日志阶段。这是增量执行器，**并非完成全部 198 个文件**。

复现命令见英文段。输出目录必须尚不存在；`misc.json#1` 是既有的一基 ID，
对应上游零基 `misc:0`。所有暂存记录按文件/序号保留。未选中、形状错误、禁用、
不支持的条件或效果明确标为 held。文件读取/解析失败在 manifest 中保留未知分母。
退出码 0 仅表示没有进程故障和已评分断言失败，不表示测试套件通过；1 表示
已评分断言失败，2 表示选择缺失、清单为空或适配器/进程故障。

证据保存提交 SHA、桥接二进制与公开客户端源码摘要、锁文件摘要、工具版本、平台、
继承的 Cargo/Rust 环境、官方归档摘要、PCRE2 版本及构建命令；同时保存选中原始
JSON 字节、执行规则、前置配置、帧、原始输出和断言的完整被测文本及客户端源码。
复现仍需固定离线镜像和相应仓库版本。无网络事务。

规则按原序拼接并保留上游 `SecDebugLogLevel 9` 前置配置；仅在准入的普通指令
子集中将其合并为一次加载。双向头部保留重复键和顺序；请求/响应体按上游每块
C 字符串截断后拼接；缺失字段使用上游空字符串/零默认值。五阶段按序执行，真实
错误保留诊断及已完成/跳过阶段。连接和 URI 经 `Request` 表示，没有独立返回值；
请求阶段发生干预时，现有桥接程序未回送宿主状态，故整例及相关检查均 held。
HTTP 评分仅针对完整执行，初始值为 200，使用真实干预更新。

正则求值复用未修改的本地 PCRE2 客户端并在证据目录内构建，不复用来源未知的
缓存程序。公开 Observer 的调试流是有界的，不等同完整原生 CustomDebugLog。
保留实际文本和 `predicate_outcome`；所有非空调试断言均 held，即使正则命中。
空调试/错误正则可匹配任意流；空审计断言是上游无操作，不表示实际日志为空。
非空错误/审计断言、解析错误分支、未知断言也均 held，绝不修改原始 expected。

`misc.json#1` 真实完成五阶段，HTTP 200 断言通过；原始调试正则在实际公开流上
求值为 false，保留 `predicate_outcome=failed`。整例 held，不记通过或兼容。
这属于适配器/API 观测覆盖限制，不能据此证明规则求值引擎差异；未猜测或模拟
原生行为，也未声称完成双端比较。

仅显式选中的普通惰性规则执行；包括、钩子、持久化、文件效果、外部资源、主机名、
数字 HTTP 版本词法投影及未知控制按 ID held。准入不是通用 SecLang 沙箱。
测试含公开引擎真实通过/错误预期失败控制、第三阶段执行、早期干预 held、加载拒绝、
进程故障、重复头、体边界、无效正则、未知字段、输入不变性和 CLI 完整报告。
仅自动执行普通原始 misc 用例，不执行其他上游用例。

未识别新增、修改或间接受影响的 unsafe/FFI 契约；Rust 变更是安全观察器和可选
验证输出。现有 Engine 原生依赖未变，未改动的 C++ 正则工具仅链接 PCRE2。
无依赖新增或锁文件变化。
