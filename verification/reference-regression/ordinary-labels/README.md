# Minimal logged-label paired examples

These fixed standalone consumers use the same `fixtures.rules` and synthetic requests only; there is no runtime input, external traffic, CRS, or cross-language FFI. The shared rule matches `REQUEST_METHOD` equal to `POST`, with `pass,log`, ID 6501, message, logdata, and two ordered tags. Four fresh transactions use the same URI and synthetic fruit header: GET/pear (negative method control), POST/pear (match), GET/pear (ruleset reuse after the different method), and GET/apple (negative method and fruit control). Each API client reads the exact same fixture bytes from the shared file. Phase 1 is invoked once per transaction; output retains the Rust outcome and native phase return, and match assertions require non-disruption. The invalid-engine control separately checks load rejection and creates no transaction.

The strict fixed report now includes `phase_observations` for each paired occurrence: the actual native integer return and Rust `Result` debug value are independently shown with availability. They deliberately have no equality verdict: native integer completion and Rust typed continuation/error have different API contracts. An observed negative native return or Rust `Err` is a call failure; a short native call list or explicit Rust `-` marker is unavailable, and is not failure or success. Missing values are never inferred from message count, expected assertion, intervention, or HTTP status. Existing raw receipt/source/version/order/digest checks remain prerequisites; legacy receipts without a phase value must not be backfilled from expectations. This is a narrowly scoped fixed consumer report, not general semantic alignment or compatibility evidence.

From a clean checkout at the repository root, with the local unmodified reference library installed:

```sh
pkg-config --modversion modsecurity  # must report 3.0.17
cargo run --locked -p ordinary-labels-rust
g++ -std=c++17 verification/reference-regression/ordinary-labels/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ordinary-labels-native
/tmp/ordinary-labels-native
```

Each consumer asserts (or checks and exits nonzero) one POST match with exactly one message and each GET control with zero messages; matches must have exact ID/content/tag order and `Continue`/non-disruptive behavior. `LOAD_ERROR` / Rust `Error: LoadError` is a rule-load failure; `INVOCATION_ERROR` / Rust processing error is a transaction API failure. Neither means “no message.” A valid run explicitly prints `messages=0` for the negative transaction. The invalid-rule control must report a parser/load error and `transaction=not-created`; it is not the negative transaction. Native ModSecurity may emit server-log warnings when no server log callback is configured; those are not invocation errors. Rust exposes `logdata` as `RuleMessage::logdata`; native public C++ API exposes it as `RuleMessage::m_data`. They are intentionally read from their respective native APIs, not guessed field names.

The local run observed matching ID 6501, `fruit method`, `method-data`, tags `fruit:synthetic` then `fruit:ordered`, on POST; GET produced no message. Both loaded the same fixture and rejected the invalid mode. These fixed observations are not a general parity claim. Native phase raw return is printed but not equated to Rust `Outcome`; interpretation is limited to the fields actually captured.

Native host-effect output is now explicitly `continue` versus `intervention`, sourced from the native transaction's observed disruptive flag and compared with the Rust call's returned `Outcome` at the matching POST and fresh-GET stages. The native transaction's observed status code is retained separately (including ordinary 200 here); it is not synthesized on the Rust side, so status comparison correctly reports missing Rust measurement rather than parity. The native `expected_outcome` remains a distinct expected-state assertion. Raw client results, stage/source bindings, and assertions remain separate. Focused KATs cover missing, swapped, wrong-expected/observed, and unavailable outcome/status data; no native outcome enum is inferred.

## 中文说明

这两个固定独立消费者只使用相同的 `fixtures.rules` 和合成请求；没有运行时输入、外部流量、CRS 或跨语言 FFI。规则匹配 `REQUEST_METHOD` 等于 `POST`，包含 `pass,log`、ID 6501、message、logdata 和两个有序 tag。四个全新事务使用相同 URI：GET/pear、POST/pear、GET/pear（不同方法后复用规则集）以及负匹配 GET/apple。另有独立的无效引擎配置控制，用于检查加载拒绝，不创建事务。

在仓库根目录的干净检出中，安装本地未修改的参考库后，执行上述命令：`pkg-config --modversion modsecurity` 必须报告 `3.0.17`，随后运行 Rust 命令、原样的 `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` 编译命令及原生程序。

两端均断言（或检查并以非零状态退出）POST 匹配有一条消息，两个 GET 控制均为零条；匹配项必须具有精确 ID、内容、tag 顺序，并保持 `Continue`/非干预行为。`LOAD_ERROR` / Rust `Error: LoadError` 表示规则加载失败；`INVOCATION_ERROR` / Rust 处理错误表示事务 API 调用失败，二者都不代表“没有消息”。有效运行会对负事务明确打印 `messages=0`。无效规则控制必须报告 parser/load 错误并显示 `transaction=not-created`，它不是负事务。未配置服务器日志回调时，原生 ModSecurity 可能输出服务器日志警告；该警告不是调用错误。Rust 使用 `RuleMessage::logdata`，原生 C++ 公共 API 使用 `RuleMessage::m_data`；示例分别读取各自实际公开类型字段，而非臆测字段名。

本地观测为 POST 匹配 ID 6501、`fruit method`、`method-data`，tag 依次为 `fruit:synthetic`、`fruit:ordered`；两个 GET 控制均无消息。两端均加载同一夹具并拒绝无效 mode。这些固定观测不构成一般性等价声明。原生 phase 原始返回值会打印，但不与 Rust `Outcome` 直接等同；结论仅限实际捕获字段。

严格固定报告在每个配对 occurrence 中增加 `phase_observations`：分别展示实测原生整数返回值和 Rust `Result` 调试值及其可用性。二者 API 契约不同，因此不作相等判定。实测负原生返回值或 Rust `Err` 属于调用失败；原生调用列表较短或 Rust 显式 `-` 标记表示不可用，不是失败，也不是成功。缺失值绝不从消息数、预期断言、干预或 HTTP 状态推断。既有原始收据、源码/版本/顺序/摘要检查仍是前置条件；旧收据没有 phase 值时不得从预期回填。本报告仅限此固定消费者，不代表一般语义对齐或兼容性证据。

### Explicit paired file KAT

Build the Rust binary and native consumer as above, then invoke `python3 verification/reference-regression/ordinary-labels/run_named_pair.py /tmp/ordinary-labels-native target/debug/ordinary-labels-rust`. This narrow coordinator invokes only `--named-pair-kat` on both clients, passing the same physical `fixtures.rules` path. Its embedded expected byte literal and SHA-256 are independent of the mutable fixture. Each client reports the length and complete hex encoding of the bytes it actually read; the coordinator verifies that measured identity and checks the fixture is unchanged before/after. It requires exact typed POST/pass/log and fresh GET nonmatch observations, separately for each client. Missing/ambiguous binding, absent/substituted output, changed bytes or client errors are unavailable, never a pass. Negative coordinator checks: `python3 -m unittest verification/reference-regression/ordinary-labels/test_named_pair.py` covers changed-input identity and missing/ambiguous binding or substituted output. Both measured records are projected through `stage_projection.project_pair` separately for POST (source index 0) and fresh GET (source index 1), with each side bound to stage and transaction identity. The report retains raw stdout/stderr/status and file identity. Focused tests exercise missing, swapped, ambiguous, mismatched stage output and unequal measured fields. The native API provides a measured integer phase return, while the native `expected_outcome=Continue` label is only an expected-state assertion and is recorded separately (native engine outcome enum is unavailable). Rust `outcome` and `rust_result` are measured return/outcome information. Host effects are narrowly checked from each client’s own public/native transaction observations; assertion labels are never treated as measured outcomes. The consumer KAT also mutates the measured Rust outcome and retains `Stop` and its corresponding `Ok(Stop)` raw observation. Because the native client has only an assertion label (`expected_outcome`), not an observed outcome enum, the outcome comparison is explicitly `invalid_or_missing` with native value absent—not a claimed disagreement or parity result. Native outcome enum and engine phase identity remain unavailable; the measured native status is retained, while the Rust status measurement is unavailable. This is not general compatibility evidence.

原生 host-effect 明确输出 `continue` 或 `intervention`，来源为原生事务实际观测的 disruptive 标志；并在匹配的 POST 与全新 GET 阶段，与 Rust 调用返回的 `Outcome` 对照。原生事务观测到的状态码单独保留（此处普通状态为 200）；Rust 侧没有伪造该测量，因此状态比较如实报告缺少 Rust 测量，而非声称一致。原生 `expected_outcome` 仍是独立的预期状态断言。原始客户端结果、阶段/来源绑定及断言分别保存。定向 KAT 覆盖缺失、交换、错误预期/实测值及 outcome/status 数据不可用；不推断原生 outcome 枚举。

### 显式配对文件 KAT

按上文构建 Rust 二进制和原生客户端后，执行 `python3 verification/reference-regression/ordinary-labels/run_named_pair.py /tmp/ordinary-labels-native target/debug/ordinary-labels-rust`。协调器仅以 `--named-pair-kat` 调用两个客户端，并传入同一个物理 `fixtures.rules` 路径；独立嵌入预期字节和 SHA-256，不从可变夹具推导；每个客户端报告实际读取字节的长度及完整十六进制内容，协调器核验该实测身份并检查夹具前后未变。分别要求精确类型化的 POST/pass/log 和新 GET 负匹配输出。绑定缺失或歧义、输出缺失或被替换、输入变化及客户端错误均不可用，不能算通过。负向测试命令为 `python3 -m unittest verification/reference-regression/ordinary-labels/test_named_pair.py`，覆盖改变输入、缺失/歧义绑定及替代输出。两个实测记录分别通过 `stage_projection.project_pair` 投影 POST（源索引 0）和新 GET（源索引 1），并按两侧阶段及事务身份绑定。报告保留原始 stdout/stderr/状态和精确文件身份。针对性测试覆盖阶段输出缺失、交换、歧义、不匹配及实测字段不等。原生 API 提供实测整数 phase 返回值；原生 `expected_outcome=Continue` 只是预期状态断言，单独记录（原生引擎 outcome 枚举不可用）。Rust `outcome` 和 `rust_result` 是实测返回/结果。Host effect 仅根据各客户端自身公开/原生事务观测进行窄范围检查；断言标签绝不冒充实测结果。消费者 KAT 还会修改 Rust 实测 outcome，并保留 `Stop` 及对应的 `Ok(Stop)` 原始观测。由于原生客户端只有断言标签（`expected_outcome`），没有实测 outcome 枚举，outcome 比较明确标为 `invalid_or_missing` 且 native 值缺失；这不代表已发现差异，也不代表一致。原生 outcome 枚举和引擎 phase 身份仍不可用；原生实测状态码会保留，但 Rust 状态码测量不可用。这不构成一般兼容性证据。

### Additive intervention pair

The named pair uses the separate `paired-intervention.rules`: it retains the original ID 6501 pass/log rule and adds ID 6502 deny/status:418 on the same POST method match. Thus the ordinary pass/log consumer and its original fixture remain unchanged. A fresh GET remains the no-intervention control. Both public API clients report host-visible intervention and status; Rust sources these from its returned `Outcome::Deny`, native from `Transaction::intervention()`. Missing status remains unavailable and is distinct from observed `continue` with no intervention. Run the same named-pair command above; output parsing preserves assertions separately from observations and raw streams. The KAT requires status 418 for POST and no status for GET; the focused consumer tests cover mismatched status, missing data, wrong expected status, and swapped stage observations.

The native named-pair producer emits `CALL` records immediately after each lifecycle API call, with transaction identity, stage, `called`, and the raw integer return. The Python adapter validates sequence and retains each record at its original output position in `observation.lifecycle_calls`, within the native report record alongside the existing stages and source identity. Calls are never inferred from expectations or schedule; legacy parser-only records without CALL lines remain parseable but have no lifecycle evidence. Malformed order is unavailable. `test_named_pair.py` covers a real native producer through the public report path, malformed ordering, and a separately labeled synthetic partial-failure ledger through accounting; assertion accounting is unchanged.

**Negative-return limitation:** this ordinary fruit-only producer cannot truthfully provide a native negative lifecycle return. On the installed public v3.0.17 (`pkg-config --modversion modsecurity` = `3.0.17`; headers report `MODSECURITY_VERSION_NUM 30170100`), the exercised implementations in `/opt/modsecurity-3.0.17/src/transaction.cc` return literal `true` from `processConnection` (line 250), `processURI` (line 443), and `processRequestHeaders` (lines 466/471), and literal `1` from `addRequestHeader` (line 597). The native KAT runtime ledger likewise observes `1` for all seven actual calls. A negative would require a failure condition, not a benign ordinary request; intentionally inducing one would violate this KAT's scope. Thus the existing expectation-mismatch KAT remains an assertion mismatch only, never negative-call evidence. The synthetic partial-failure KAT carries a positive prefix, a negative raw return, and no later-call records through stage accounting; it is explicitly synthetic and separate from native runtime observations. No claim of a native negative-return observation is made.

原生 named-pair producer 会在每次生命周期 API 调用后立即输出 `CALL` 记录，包含事务身份、阶段、`called` 状态和原始整数返回值。Python adapter 校验记录顺序，并将每条记录及其原始输出位置保存在原生报告记录的 `observation.lifecycle_calls` 中，与现有阶段记录及源身份并存。绝不根据预期或调度推断调用；不含 CALL 行的旧式解析器输入仍可解析，但不具备生命周期证据。顺序格式错误视为不可用。`test_named_pair.py` 覆盖真实原生 producer 经公共报告路径以及错误顺序；另有明确标注的合成部分失败账本经核算路径测试；断言核算语义保持不变。

The Rust client now emits one `CALL` record immediately after each actual `process_request_headers()` invocation. Its `result` is the Rust `Result<Outcome, Error>` Debug value returned by that call (for example `Ok(Deny { status: 418, rule_id: 6502 })` or `Ok(Continue)`); it is not an invented native integer. `api_calls` is retained for both clients with original stdout positions, transaction and stage identity, result type, and explicit availability. The live named-pair invocation requires those actual call records; missing records or any malformed `CALL ` line make that run unavailable. Historical otherwise-well-formed records without call evidence remain parseable and explicitly report `api_calls_availability=unavailable` with an empty list; absence is never inferred from a scheduled stage. `source_index` is the original zero-based stdout line position, before protocol lines are filtered. The public-producer KAT projects the Rust call evidence, alongside native calls, while existing stage assertions remain separate. Rust errors are preserved as typed-result text when emitted; invocation-level errors still make the paired result unavailable rather than passing.

Ordinary in-memory `ClientObservation.stage_record` also carries measured POST-stage `message`, `logdata`, and ordered `tags` from typed KAT observations into `actual.stages`. These come from observed KAT lines, not declarations or expected assertions. Empty strings and repeated tags are retained. The sibling GET stage has no such measurements, so no values are fabricated. The report projects these same fields. Engine phase and pairing identity are not reconstructed beyond explicit bindings.

### Supplied-observation report design

The named protocol emits a selected message ID and labels, not a complete ordered
message ledger. `rule_id` now compares that observed selected identity (only with
positive message count and nonzero ID; zero is also the producer's sentinel).
No ID is copied from the fixture, expected outcome or another transaction.
`retained_messages` defaults to unavailable on both typed transaction records.
Only a caller that actually measured complete ordered records may supply this
optional channel; synthetic KATs supply it explicitly, including a measured empty
GET ledger. Count zero alone never manufactures a ledger or flat labels.

The batch adapters likewise preserve optional supplied labels/records and their
availability markers only when present; ordinary native output without them
remains unavailable. Missing, null, malformed and explicitly unavailable channels
are never measured equal. Legitimate empty arrays and strings remain values;
ordered duplicates and observed rule IDs participate in comparison. Summary
counts use only `equal`/`different`, independent of assertion verdicts or receipt
admission. The synthetic stage reports do not claim full runtime admission,
compatibility, suite coverage or engine/native execution.

The ordinary typed-label report keeps the fresh GET's measured `messages=0`,
outcome and host effect, while selected-message labels and ID are unavailable
for that transaction. This is not an empty-message-ledger observation: the
legacy client protocol supplies no complete ledger. A synthetic full-report
KAT separately demonstrates that an explicitly measured `messages: []` is
comparable, while missing, null, malformed, or marked-unavailable channels are
not. Rule IDs in complete synthetic message records are compared as observed
association data; expected IDs are never substituted. Ordered repeats remain
significant. A complete message record without an observed `rule_id` has
unavailable association and is not counted as equal even when its other labels
match. Coverage counts only measured equal/different fields.

### Rust client self-tests

The permanent unit tests exercise the ordered GET/POST/GET/GET observations,
byte-valued URI and repeated headers, malformed rules and unsupported options.
They assert that load and file errors are errors, whereas a valid no-match is a
successful `Continue` with no messages. Run the scoped checks from the workspace
root with `cargo test --locked -p ordinary-labels-rust`,
`cargo clippy --locked -p ordinary-labels-rust --all-targets -- -D warnings`,
`cargo +nightly fmt --all -- --check`, and
`cargo llvm-cov -p ordinary-labels-rust --locked --json`. Coverage is scoped to
this package; no files are excluded. This is synthetic client self-test
coverage, not suite coverage or an engine compatibility claim.
