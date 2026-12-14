# Slate differential harness

Slate is a verification-only JSONL batch comparator. It launches one persistent actual adapter and one persistent reference adapter; each accepts one compact v1 case per line and returns exactly one JSON observation per line. Adapter stderr is reserved for diagnostics. The harness retains the original decoded case and both raw observations for every discrepancy, alongside semantic normalized forms. Non-equal rejection reasons, logs and later observations remain significant. Adapter failure is not equality. Every accepted transaction observation must carry `transaction_id` equal to `slate-tx-N`, where `N` is its zero-based ordinal in the input batch. Both adapters assign this ID from that ordinal; Slate rejects missing, duplicate, extra, or reordered identities before comparison. Rejected rule loads retain their empty transaction list.

Each request uses the transport envelope `{"dispatch_id":"slate-dispatch-<case id>","case":<v1 case>}`. Each response, including a load rejection or adapter error, must echo the exact `dispatch_id`. Slate validates this correlation before validating or comparing the observation, then removes the transport-only field from semantic output. Missing, stale, or mismatched IDs are adapter failures; otherwise-valid observations must never be compared under the wrong request. This also applies to persistent adapters serving multiple dispatches.

The command is `slate-diff ACTUAL_ARGV_JSON REFERENCE_ARGV_JSON [EVIDENCE_DIR]`; each argv is a JSON string array (preserving arguments with spaces), and stdin is a stream of v1 cases. The evidence directory must not already exist: Slate atomically reserves it and exclusively creates each evidence file, refusing collisions rather than overwriting. Adapter timeouts are reported as adapter failures; partial observations before timeout are incomplete and must not be treated as equality. The adapter transport is deliberately external so the production engine has no dependency on Slate. `reference.cpp` provides a persistent public-API reference executable; compile it explicitly against `/usr/local/lib/libmodsecurity.so.3`, with `/usr/local/lib` runtime path. The binary checks the header version. The live fixture `evidence/persistent-ip-counter.jsonl` increments a persistent IP collection in one transaction and checks it in the next; both adapters emitted the matching rule-2 log in the second transaction. Raw observations and an incomplete verdict are retained in `evidence/persistent-ip-counter-live.json`. This is tool plumbing evidence only, not compatibility validation. Candidate store snapshots remain unavailable, so this tests persistence through a subsequent rule effect rather than claiming complete store observability.

Normalization is scoped to the schema-defined JSON audit `transaction` object. Numeric `timestamp`/`time_stamp` values retain signed offsets from the first numeric timestamp in the compared sequence; ordering, duplicates, gaps, and field presence remain significant. Absolute common-baseline shifts therefore normalize, but changed intervals do not. Unsupported string formats remain explicit evidence, not normalized; temporal equivalence is unverified. Arbitrary nested literals (including request/response fields with similarly named keys) remain meaningful. Raw output is preserved. The candidate adapter uses a fixed synthetic timestamp while native ModSecurity uses the wall clock, so temporal equivalence is incomplete. Candidate TX byte arrays and reference UTF-8 strings are projected to the same exact bytes, while per-phase ordering and availability remain significant. Header/body chunks are passed in order, but full header/body output equivalence is not observable in the shared audit projection. Transaction reduction replays the same case against both persistent adapters, requires the same first differing path and leaf values, and never reduces a nonempty stream to zero transactions. Unsupported input must be rejected by adapters, never silently treated as a pass.

## Development

Run `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo +nightly fmt --all -- --check`, and `cargo llvm-cov --locked --all-targets`. Rust dependencies are pinned in Cargo.lock. Rust sources contain no unsafe code.

## 中文

Slate 是仅用于验证的 JSONL 批量差异比较器。它启动一个持久运行的被测端适配器和一个参考端适配器；每个适配器每行接收一个紧凑 v1 用例，并每行返回一个 JSON 观测结果。标准错误仅用于诊断。对于每项差异，工具保留原始解码用例、双方原始观测和语义规范化结果。拒绝原因、日志和后续观测不一致仍然是差异。适配器失败绝不等同于行为相同。每个被接受的事务观测必须携带 `transaction_id`，其值必须为输入批次中从零开始的序号对应的 `slate-tx-N`。两端适配器均按该序号赋予 ID；Slate 在比较前拒绝缺失、重复、多余或乱序的身份标识。规则加载被拒绝时仍保留空事务列表。

每个请求使用传输封套 `{"dispatch_id":"slate-dispatch-<case id>","case":<v1 case>}`。每个响应（包括规则加载拒绝或适配器错误）都必须原样回传 `dispatch_id`。Slate 先验证请求关联标识，再验证或比较观测结果，随后从语义结果中移除仅用于传输的字段。缺失、过期或不匹配的标识均视为适配器失败；绝不能将有效但对应错误请求的观测进行比较。持久适配器连续处理多个请求时同样适用。

命令为 `slate-diff ACTUAL_ARGV_JSON REFERENCE_ARGV_JSON [EVIDENCE_DIR]`；每个 argv 均为 JSON 字符串数组（保留含空格的参数），标准输入为 v1 用例流。证据目录必须尚不存在：Slate 会原子预留该目录，并独占创建每个证据文件；遇到冲突时拒绝而不覆盖。适配器超时会报告为适配器失败；超时前的部分观测不完整，不得视为行为相同。适配器接口独立于生产引擎，生产引擎不得依赖 Slate。官方参考适配器必须明确链接 `/usr/local/lib/libmodsecurity.so.3`（而非系统版本），启动时校验 `MODSECURITY_VERSION == 3.0.17`，且仅使用公开 API。每个用例须隔离状态，并支持同一用例内按序执行多个事务。公开 API 参考适配器已包含并经过实际构建和运行；候选适配器针对独立提供的引擎 checkout 构建。候选适配器使用固定合成时间戳，而原生 ModSecurity 使用墙上时钟；时间等价性尚未证实。两适配器端到端自测仅验证工具流程，不构成兼容性验证。

规范化仅作用于 schema 定义的 JSON audit `transaction` 对象。数值型 `timestamp`/`time_stamp` 保留相对于序列首个数值时间戳的有符号偏移；顺序、重复值、间隔及字段存在性均保持显著性。因此共同基准平移会规范为相同值，间隔变化则不会。无法支持的字符串格式作为明确证据保留，不作规范化；时间等价性仍未验证。任意嵌套字面值（包括 request/response 中同名字段）仍有意义。保留原始输出。候选适配器采用固定合成时间戳，而原生 ModSecurity 使用墙上时钟，因此时间等价性尚不完整。事务缩减器会通过同一对持久适配器重放候选输入，并要求差异路径及叶值保持一致，且不会将非空事务流缩减为空。现场运行证实重放后仍有差异；当前语义签名较保守，如果差异移动到不同事务索引，可能阻止缩减。适配器必须拒绝不支持的输入，不得将其静默视为通过。

## Dependency provenance / 依赖来源

Direct dependencies pinned by this workspace are serde 1.0.219 and serde_json 1.0.28. The committed lockfile also includes transitive crates. Every locked crate still requires a per-version `pubtime` check from the crates.io sparse index and retained evidence showing publication more than 336 hours before introduction; `cargo audit` and `cargo deny` also remain required. Dependency-age evidence and current audit/deny results have not yet been recorded.

## Current status / 当前状态

This is an incomplete bootstrap comparator, not an approved verification tool. `candidate.rs` and `build-candidate.sh` form an optional bridge compiled against a separately supplied engine checkout (`MODSEC_SOURCE`); the checkout is not committed or used as a Slate dependency. The candidate reuses one compiled Engine across ordered transactions, and the reference reuses one RulesSet. `evidence/persistent-ip-counter-live.json` captures a live equal semantic observation with an explicit incomplete verdict. The candidate adapter uses a fixed synthetic timestamp, while native ModSecurity uses the wall clock; temporal equivalence is not established. The candidate reports typed deny/redirect interventions and structured rule IDs; audit rendering uses fixed synthetic identity but is absent unless enabled by rules/config. Direct persistent-store snapshots, full audit/log effects, response protocol mapping and all rejection details remain gaps. Generated streams, dependency-age evidence, audit/deny, coverage and complete candidate observation remain outstanding. No smoke result is formal compatibility evidence.

Audit parity is specifically **not established**. Current comparison projects selected shared transaction metadata; it does not preserve and compare the complete reference audit record, every one-sided field, complete headers/bodies, or all host/log callbacks. Missing raw audit on an adapter is not proof that its counterpart has no omitted field. Next steps are to capture a typed, versioned complete audit/log schema from each adapter, preserve unknown and one-sided fields in comparison, add source-built paired regressions for field additions/omissions and disruption timing, and verify those observations independently before making any parity claim. The present projection and smoke tests earn no audit compatibility credit.

当前项目仍是未完成的引导期比较器，不是已批准的验证工具。已提供公开 API 参考适配器和基于独立 engine checkout 构建的候选桥接程序。2026-12-13 已成功构建候选桥接和公开 API 参考适配器，并通过两事务批次实际运行。自动缩减将规则日志 rule-ID 差异缩减为单事务，保留同一差异签名并重放；原始证据见 `live-reducer-evidence.json`。这仅是工具自测证据，不是兼容性验证。公开 API 参考端可在 phase 边界采样 TX 值，但 Rust 宿主可见数据（尤其持久集合和完整效果）尚未完全纳入可比范围。生成流、依赖年龄证据、audit/deny、覆盖率及完整候选适配器仍未完成。不得把 smoke 或工具自测视为正式兼容性验证。

审计日志兼容性**尚未得到证明**。当前比较仅投影选定的共享事务元数据；未保留并比较完整参考审计记录、每个单侧字段、完整请求/响应头体或全部宿主日志回调。适配器未提供原始审计信息，不代表另一侧没有被遗漏的字段。后续应从双方捕获类型化且带版本的完整审计/日志 schema，在比较中保留未知字段和单侧字段，增加字段新增/缺失及干预时序的源代码构建配对回归，并由独立验证确认后再讨论一致性。当前投影和 smoke 测试不构成审计兼容性证据。

The expiry sequence under `evidence/expiry-sequence/` exercises `initcol`, a stored value, `expirevar`, a pre-expiry transaction, and a 2200 ms wait before the post-expiry transaction, on both persistent adapters. Retained unmodified observations show matching rule effects across adapters; the regression asserts this. Since direct candidate persistent-store snapshots remain unavailable, the verdict is still explicitly incomplete/tool-developer-only. The reference adapter emits explicit phase IDs beside return codes and never associates legacy sparse return arrays with guessed phase slots.

`evidence/ordered-bytes.jsonl` is a live equivalent case with duplicate ordered request headers encoded as byte arrays and a request body delivered as two byte chunks. Its rules observe the second duplicate header during RequestHeaders and the concatenated `ab` body during RequestBody through public `TX:header` / `TX:body` probes. The live comparison in `evidence/ordered-bytes-live/` shows both observations match exactly as bytes at those phase boundaries. This is adapter schema and transport evidence only; the broader full header/body observation gap remains.

### Paired audit/phase-stop probes

`evidence/phase-stop-audit-probes.jsonl` contains offline synthetic deny,
redirect, clean-with-audit, and clean-with-audit-unconfigured transactions.
It includes zero-probe and multiple-probe cases. The reference bridge emits one
snapshot per completed phase (including an empty `values` list), with all
requested probes in order; the candidate's redirect URL byte vector and the
reference UTF-8 URL are compared as exact bytes. Raw observations retain their
original string/array forms; malformed byte types or values outside `0..=255`
are rejected, not coerced.
Every synthetic rule fixture explicitly sets `SecRuleEngine On`, so deny and
redirect do not rely on the reference engine's unset default. Feed it to
`slate-diff` with the candidate and reference adapter commands; raw adapter
observations retain audit JSON and intervention data, while the comparator
compares audit metadata (including `is_interrupted`) only when both configs
explicitly enable auditing. Audit enablement itself is compared so equal HTTP
status/intervention cannot mask a configuration mismatch. Candidate `logs`
now projects `State::server_logs()` (host callback-visible events), and
`audit_logs` separately retains every raw state log, including disruptive
messages that are not callback events. Unmodified paired development runs are
retained in `evidence/phase-stop-live/`; deny and redirect exercise the actual
host intervention calls on the reference side and `take_intervention` on the
candidate side before audit rendering. In the current five-case actual-CLI
run, deny and both redirects, plus clean-with-audit, report differences at
`audit.messages`; the clean unconfigured case compares equal. This records
adapter-output/projection differences, not proof that engine semantics differ.
Raw reference audit messages contain rule details absent from the candidate
projection. The 302/307 status and exact URL bytes agree in this run; raw
intervention shapes remain distinct. Verdicts remain explicitly incomplete
and are not formal compatibility results.

The configured audit-part probes separately exercise positive H+B inclusion
and explicit H/B omission. Fresh raw observations show the audit transaction
contains the known message and request header in the H+B case, while both are
absent from the candidate and reference audit transaction in the omission case.
Candidate `audit_logs`/host logs can still expose the rule message outside the
audit-part projection; that is a distinct observation, not evidence that H was
included in the audit record. This narrow result does not establish full audit
parity.

`evidence/phase-stop-audit-probes.jsonl` 包含离线合成的 deny、redirect、启用审计的
clean，以及未配置审计的 clean 事务，覆盖零个和多个探针。参考桥接程序会为每个完成的
阶段输出一个快照（即使 values 为空），并按请求顺序保留所有探针；候选端重定向 URL
字节数组与参考端 UTF-8 字符串按精确字节比较。原始观测保留其字符串/数组形式；错误的
字节类型或超出 `0..=255` 的数值会被拒绝，不会强制转换。每个规则夹具显式启用
`SecRuleEngine On`，deny/redirect 不依赖参考引擎默认值。比较器仅在两端配置均明确启用审计
时比较包括 `is_interrupted` 在内的审计元数据，并单独比较审计启用配置。候选 `logs`
投影 `State::server_logs()`（宿主回调可见事件）；`audit_logs` 则保留所有原始状态日志，
包括非回调事件的干预消息。当前五例真实 CLI 运行中，deny、两个 redirect 和启用审计的
clean 在 `audit.messages` 上报告差异；未配置审计的 clean 相等。这记录的是适配器输出/投影
差异，不证明引擎语义不同。最初的原始证据方向曾被写反：`actual_raw`（Rust 候选端）包含 `transaction.messages`，而 `reference_raw` 因 `reference.cpp` 调用 `tx.toJSON(0)`（未请求可选审计部分）而缺失该字段。参考适配器现通过公开 `AuditLog::getParts()` 读取规则集掩码，按顺序使用公开事务 `m_auditLogModifier` 和 `addParts`/`removeParts` 应用修改，再以 `toJSON(mask)` 序列化。新增配对原始断言覆盖消息部分 H 和请求头部分 B；显式省略 B/H 在参考端和候选端的原始审计输出中均验证为缺失。正向 H+B 用例验证两端均包含消息和请求头。此有限结果不代表完整审计兼容。未配置审计与启用审计仍是独立观测。本轮 302/307 状态码
及精确 URL 字节一致，原始干预结构仍不同。所有结果均明确为不完整，不构成正式兼容性结论。

### Observation schema validation / 观测结构验证

The CLI rejects enabled-audit observations unless each transaction supplies
exactly one non-null audit record or a string `audit_error`; audit errors remain
in the comparable view rather than disappearing during projection. Audit
transport types and reference probe sample/value shapes are validated before
comparison. This guards against malformed or one-sided missing audit data
being mistaken for equality. These checks validate adapter output, not engine
compatibility.

CLI 在比较前拒绝审计已启用但事务未提供审计记录或错误的观测；每个事务必须且只能提供非空审计记录或字符串 `audit_error`。审计错误保留在比较结果中，不会在投影时丢失。比较前还会校验审计传输类型及参考端探针样本和值的结构。这可防止格式错误或单侧缺失审计被误判为相等。此检查验证适配器输出，不代表引擎兼容性。

### Redirect status projection / 重定向状态投影

The candidate serializes redirect URLs as byte arrays; the reference serializes UTF-8 strings. The comparator maps both representations to exact URL bytes for comparison, while preserving the raw observations. It strictly rejects non-byte array elements, out-of-range values, and unsupported URL types. This does not equate absent or null URLs with a real URL, nor infer missing status.

候选端将重定向 URL 序列化为字节数组，参考端则为 UTF-8 字符串。比较器将两种表示映射为精确 URL 字节进行比较，同时保留原始观测。非字节数组元素、超出范围的值和不支持的 URL 类型均会严格拒绝。此处理不会把缺失或 null URL 等同于实际 URL，也不会推断缺失状态码。

### Live paired probes and tool failure handling (2026-12-14)

The `tests/phase_probe_cli_smoke.py` regression builds both adapters and runs
the actual Slate CLI on this checked-in JSONL. It checks zero/multiple probes,
one reference snapshot per completed phase, ordered probe values and redirect
raw/canonical URL representations. Current retained paired evidence includes
307 redirect observations; earlier records that stated no paired 307 run are
historical and superseded. Raw deny/redirect intervention structures differ,
but their comparable status and URL bytes agree. The current CLI differences
are in audit-message projections (candidate absence versus reference message
details), an adapter-observation discrepancy whose engine-level semantic
interpretation is unresolved. Clean-with-audit also differs on audit-message
presence; the unconfigured clean case compares equal. These findings are
preserved, not normalized away. Neither the smoke nor these limited observations establishes
complete logging, audit, response, rejection, or persistent-store behavior.
Adapter errors remain failures, not equality. This remains incomplete
bootstrap tooling, with no formal compatibility or release claim.

这些观测被保留，不会通过规范化抹除。该冒烟与有限观测均不能证明完整日志、审计、响应、
拒绝或持久集合行为。适配器错误仍是失败，绝不视为相等。该工具仍处于不完整引导阶段，
不作正式兼容性或发布声明。

`tests/phase_probe_cli_smoke.py` 会构建两种适配器，并使用本文件中的 JSONL
运行真实 Slate CLI。该回归覆盖零个/多个探针、参考端每个已完成阶段恰好一个快照、
有序探针值，以及重定向 URL 原始/规范化表示。当前保留的配对证据已包含 307
重定向观测；先前声称没有配对 307 运行的记录属于历史状态，现已过时。deny/redirect
干预原始结构不同，但可比较状态码和 URL 字节一致。本轮 CLI 差异位于审计消息投影
（候选端缺失，参考端包含消息细节），这是适配器观测差异，其引擎层语义尚未确定。
启用审计的 clean 用例也在审计消息是否存在方面不同；未配置审计的 clean 用例相等。
这些发现被保留，不会被规范化抹除。此冒烟及有限观测均不能证明完整日志、审计、响应、
拒绝或持久化集合行为。适配器错误仍是失败，绝不视为相等。该工具仍处于不完整
引导阶段，不作正式兼容性或发布声明。
# Slate

Slate is a batch differential harness for comparing ModSecurity-compatible
engines. Build and run it from this directory with `cargo test --locked`.

## Standalone candidate adapter

`build-candidate.sh` copies the checked-in `candidate.Cargo.lock` into a unique `mktemp -d` child of `SLATE_CANDIDATE_BUILD` (default parent `/tmp/slate-candidate`), writes the temporary manifest, and uses `cargo build --locked`. It then runs all-target Clippy with `-D warnings` and checks `candidate.rs` with nightly rustfmt, Edition 2024. Set `MODSEC_SOURCE` to an independent engine checkout. The script explicitly sets `--target-dir` inside that unique child and never deletes caller-owned paths. The lock is generated for the supplied standalone manifest and pins its complete transitive dependency graph.

独立候选适配器

`build-candidate.sh` 将已纳入版本控制的 `candidate.Cargo.lock` 复制到 `SLATE_CANDIDATE_BUILD` 下由 `mktemp -d` 创建的唯一子目录（默认父目录 `/tmp/slate-candidate`），生成临时清单并使用 `cargo build --locked`。随后对所有目标运行带 `-D warnings` 的 Clippy，并以 nightly rustfmt 按 Edition 2024 检查 `candidate.rs`。将 `MODSEC_SOURCE` 设置为独立引擎检出目录。脚本显式设置 `--target-dir` 到该唯一子目录内，且不会删除调用方拥有的路径。此锁文件对应所提供的独立清单，并固定完整传递依赖图。

## Dependency policy

`deny.toml` limits registry dependencies to crates.io and permits MIT,
Apache-2.0, Unicode-3.0, and BSD-3-Clause licensed packages. The committed
lockfile's registry dependencies and their crates.io `pubtime` values, read
from Cargo's sparse-index cache, were checked on 2026-12-14. All are more than
336 hours old on that date:

| Crate | Version | crates.io pubtime (UTC) |
|---|---:|---|
| itoa | 0.4.8 | 2021-08-22T05:23:32Z |
| proc-macro2 | 1.0.107 | 2026-07-19T00:18:25Z |
| quote | 1.0.47 | 2026-07-19T00:16:57Z |
| ryu | 0.2.8 | 2019-05-02T00:29:22Z |
| serde | 1.0.219 | 2025-03-09T19:13:49Z |
| serde_derive | 1.0.219 | 2025-03-09T19:13:28Z |
| serde_json | 1.0.28 | 2018-09-19T05:03:12Z |
| syn | 2.0.119 | 2026-07-15T00:23:48Z |
| unicode-ident | 1.0.27 | 2026-10-12T04:20:27Z |

### Two-dispatch intervention smoke

Run `python3 tests/intervention_dispatch_smoke.py` from this directory with the
independent Rust checkout at `/tmp/engine` (or set `MODSEC_SOURCE`). It builds
the public-API C++ reference with `-Wall -Wextra -Werror`, builds the Rust
candidate adapter, and sends eight envelopes through each persistent process.
The smoke requires exact dispatch-ID echoes, no protocol errors, `null` for the
non-disruptive intervention, and an intervention object for the deny case. It
checks the reference object's exact keys (`status`, `disruptive`, `log`) and
retains the candidate's typed `deny` shape separately: those projections are
different and this smoke does not claim parity. Raw paired observations are
written outside the repository to `/tmp/slate-intervention-smoke.json` (or
`SLATE_SMOKE_EVIDENCE`); the script leaves no binaries or generated files in
the source tree. This is adapter regression evidence only, not compatibility
validation.

The host `http_response.status` metadata is always available on both adapters:
an omitted transaction status resolves to the protocol default 200. This host
input remains observable even if a disruptive rule prevents `ResponseHeaders`
from being delivered. It is distinct from audit `http_code`, engine `STATUS`,
and intervention status. The synthetic fixtures explicitly set `SecRuleEngine On`; audit-on fixtures
also set `SecAuditEngine On` and `SecAuditLogFormat JSON` on both adapters, with
a separate explicit-Off control. The smoke distinguishes actual host HTTP
response status (including availability) from intervention status and the
candidate engine's `STATUS`. The reference public API's `Transaction::toJSON(0)`
returns diagnostic JSON even with audit Off, so config metadata determines
whether that output is an audit observation.

### 两次分发干预冒烟测试

`http_response.status` 宿主元数据在两端始终可用：事务未提供 status 时解析为
协议默认值 200。即使干预规则阻止 `ResponseHeaders` 阶段传递，该宿主输入仍可观察。
它与审计 `http_code`、引擎 `STATUS` 和干预状态码相互独立。在本目录运行
`python3 tests/intervention_dispatch_smoke.py`，并确保独立的 Rust checkout 位于
`/tmp/engine`（或设置 `MODSEC_SOURCE`）。脚本以
`-Wall -Wextra -Werror` 构建公开 API C++ 参考适配器，构建 Rust 候选适配器，
并向各自的持久进程发送八个封套请求。测试要求精确回显分发 ID、无协议错误、
非干预结果为 `null`，拒绝结果为干预对象。脚本检查参考对象的精确键
（`status`、`disruptive`、`log`），并分别保留候选端的类型化 `deny` 结构；
两者投影不同，本测试不宣称行为兼容。原始配对观测写入仓库外的
`/tmp/slate-intervention-smoke.json`（或 `SLATE_SMOKE_EVIDENCE`），不会在源码树
留下二进制或生成文件。此结果仅为适配器回归证据，不是兼容性验证。
