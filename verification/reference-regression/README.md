# Native reference transaction probe

The runner emits an ordered `phase_calls` ledger for request headers, request
body, response headers, response body, and logging. `called` means the native
API was invoked; an intentionally skipped request-body call is `omitted`, not
synthesized as Continue. Integer returns are retained only for APIs that return
one. `processLogging` is void: its call is actual but its return is explicitly
unavailable; log callbacks remain separate raw evidence. An intervention URL
is only a literal observation (such as synthetic `/fruit/pear`); the tool never
follows it. Legacy `stages` remains unchanged. The ledger does not claim full
connector behavior.

`run_fixture.py` uses Python's standard-library JSON decoder on an unmodified
ModSecurity regression fixture and sends a length-delimited-by-line hex frame
through stdin to the C++ public-API runner. Hex framing preserves arbitrary
UTF-8 byte sequences (including tabs/newlines) without shell interpolation.
The runner loads the record's actual rules and executes its request locally;
there is no listener or network traffic.

The adapter preserves `request.http_version` (default `1.1`) and the harness-level `client`/`server` `ip` and `port` fields (defaults empty address and port 0). The native call uses `processConnection(client, port, server, port)` then `processURI(uri, method, version)`. These defaults match the v3.0.17 regression harness. The adapter passes request and response headers, the fixture response status (default 200 only when absent), and string-array body chunks to
the native public API. It records the return code and intervention (presence,
status, and URL) after request headers, request body when supplied, response
headers, and response body. Fixture `http_code` is evaluated separately from
actual observations. `http_status_observation` identifies the status source:
public intervention, explicitly supplied host status, or unavailable host
status. A harness default is identified separately, never promoted to an
observed host result. Stage and raw evidence do not depend on expectations.

Synthetic KATs in `test_runner.py` exercise the real native producer with
independent version and client/server address/port values. Each matching rule
produces a distinct observed deny status; omitted version, empty addresses, and
zero ports independently check the documented defaults. Invalid metadata types fail before runner execution. Reproduce after
building the runner with the command below using
`python3 -m unittest verification.reference-regression.test_runner`. These are
offline synthetic checks, not corpus runs or claims of full harness parity;
see `verification/gaps/T891-native-request-metadata.md` for evidence and limits.
The suite also sends a synthetic fruit transaction through the real batch
producer and report join with a deliberately wrong HTTP expectation. The report
retains the source identity, failed assertion, and actual phase-call ledger;
the failure is not converted into a pass or inferred from the expectation.
Unsupported shapes and malformed runner output fail
closed. The first regression record in
`action-block.json` is intentionally a parser-error case, so the second record
is used to exercise successful loading, transactions, and the fixture's
`http_code` assertion:

```sh
g++ -std=c++17 smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ms-reference-runner
python3 run_fixture.py /opt/modsecurity-3.0.17/test/test-cases/regression/action-block.json 1
```

Expected: `HTTP 400 matches fixture expectation` with the real stage trace.
Run automated known-answer, discriminating expected-status mismatch, and
malformed-input checks with `python3 -m unittest verification/reference-regression/test_runner.py`.
This is a local fixture-only harness, not coverage of the full regression
corpus. It does not yet normalize/assert every observable, include response
status from fixture data, or assert full logs/captures/collections. No live
target is contacted.

For a source-indexed corpus replay, run `python3
verification/reference-regression/run_batch.py /opt/modsecurity-3.0.17/test/test-cases/regression`.
It emits one JSONL record per source case plus a final denominator summary.
Each record retains the decoded original case and successful native
observations. Unsupported adapter shapes are `unhandled`; rejected rules,
runner errors and expectation mismatches are `failure`. Relative rule includes
resolve with the source fixture directory as process working directory. The
summary is a replay count, not a pass rate: only the `observed` count completed
the implemented predicates. Every source row contributes exactly once to
`observed`, `failures`, or `unhandled`; category totals also sum to `cases`.
`observed` means an implemented predicate matched (including a matching parser-
rejection regex), or no supported predicate was requested. It does not mean
every expected field was checked. Missing evidence is recorded in
`expected_assertions` and categorized `missing_assertion_evidence`, distinct from
adapter errors. Assertion mismatches (including error-log regex) are failures
and never also observed. Runner/setup/output failures are adapter errors unless
classified as native rule-load rejection; matching rejection predicates are
observed, while missing/mismatched expectations are failures. `categories` is
mutually exclusive. This adapter does not verify all fixture semantics or
establish compatibility.

Each case row carries a join identity: absolute `source_root`, POSIX
`relative_path` beneath it, zero-based `ordinal` in that file, and SHA-256 of
the exact source file bytes. Join on all four fields; basename and legacy
display `source` alone are not unique. `raw_case` preserves per-case
expectations. Invalid/unreadable JSON and invalid root shape are file-scoped
records (no invented case ordinal); child launch, timeout, nonzero exit, and
malformed JSON output are case-scoped and retain the declared case. A structurally valid child JSON observation is retained even on nonzero exit; the row remains a failure (`child_nonzero_result_valid`) and keeps its exit code/output, while individual predicates are evaluated only against reliable structured observations. This separates an assertion failure from unavailable transport without treating the process as successful. Malformed child results retain bounded,
JSON-safe stdout/stderr snippets (16 KiB each) and full-stream byte counts and
SHA-256 digests; timeout rows retain any output captured by the subprocess API.
Earlier rows remain available if a later case fails.
Rust-side inventory/join parity remains future work in the Rust batch adapter.

### Native batch stage projection

#### Paired local stage-producer KAT boundary (T-1158)

This adapter currently cannot make a paired same-rule-byte measurement. The
native `run_batch.py` public entrypoint accepts a directory of regression JSON
records; its `rules` field is interpreted as fixture data by `run_fixture.py`.
The Rust `run_rust_batch.py` entrypoint accepts a different JSON record
protocol, and converts its `rules` array into Engine input by appending LF to
each decoded string. Their source identity, input bytes, and invocation
contracts are therefore distinct. `stage_projection.py` projects already
produced records; it does not invoke either producer or attest a common source.

Consequently no result from these interfaces alone may claim that one physical
SecLang byte buffer was fed through both producers, that both measured
observations belong to the same actual execution stage, or that a paired report
contains both producers. Synthetic projection records are not a substitute.
Missing or invalid source-stage binding must remain unavailable/unreliable.
The missing interface is a named-input-only coordinator (or producer API)
which takes one byte buffer, derives both producer inputs without changing the
SecLang bytes consumed by Engine/reference, records that exact digest, invokes
both public producers on the same named benign request, and returns the two
unaltered raw observations plus explicit stage/lifecycle bindings in one
report. Until that exists, no paired stage result is asserted here. No corpus,
default inventory, host effect, or traffic is involved in this limitation.

`adapt_native_batch` consumes the real `run_batch.py` row fields: `source_root`,
`relative_path`, `source_sha256`, `ordinal`, `execution`, `child_exit_code`, and
`observation.stages`. Each explicit manifest binding names `source_index` and
the exact producer `source_stage` string (for example `request_headers`), plus
the destination stage and transaction. Missing or mismatched source-stage
evidence remains unobserved; it is never matched through an absent phase field.
The original row is retained. A native stage's `status` is the FFI return code
(zero means ordinary continuation), not an HTTP status: projection exposes it
as comparable `status` only when `intervention` is true. Lifecycle reliability
also requires the producer's phase-call ledger; incomplete/missing lifecycle
evidence is unavailable, and a rejected/failed run is unreliable. Synthetic
fruit-label projection tests are schema KATs, not native HTTP-status claims.

## 中文说明

### 配对本地阶段生产器 KAT 边界（T-1158）

当前适配器无法完成同一规则字节的配对测量。原生 `run_batch.py` 公共入口接收
回归 JSON 记录目录，由 `run_fixture.py` 按夹具协议解释 `rules` 字段；Rust
`run_rust_batch.py` 接收不同的 JSON 协议，并将规则数组中的解码字符串逐条追加 LF
转换为 Engine 输入。两者的输入字节、来源标识和调用约定不同。`stage_projection.py`
只投影已生成记录，不调用生产器，也不证明二者具有共同来源。

因此，现有接口不能支持“同一物理 SecLang 字节缓冲区输入两个生产器”、“两个实测观察
属于同一真实执行阶段”或“配对报告包含两个生产器”等结论。合成投影记录不能替代实际
观察。缺失或无效的来源阶段绑定必须保持不可用/不可靠。缺少的接口是仅接受命名输入的
协调器（或生产器 API）：接收单一字节缓冲区，派生两端输入且不改变 Engine/原生端所消费的
SecLang 字节，记录该字节的精确摘要，对同一个命名的良性请求调用两个公共生产器，并在单一
报告返回两端未经修改的原始观察以及显式阶段/生命周期绑定。在该接口实现前，不声称存在
配对阶段结果。此限制不涉及语料、默认清单、宿主副作用或流量。

运行器另输出有序 `phase_calls`，依次记录请求头、请求体、响应头、响应体和
日志阶段。`called` 表示确实调用了原生 API；未调用的请求体阶段显式记为
`omitted`，绝不合成为 Continue。仅对返回整数的 API 保存返回值。
`processLogging` 是 void：实际调用已记录，但返回值明确标为不可用；日志回调
仍作为独立原始证据保留。干预 URL 只作为字面观测（例如合成值 `/fruit/pear`），
工具绝不访问该 URL。旧版 `stages` 保持兼容；该记录不代表完整连接器行为。

可通过 `python3 verification/reference-regression/run_batch.py
/opt/modsecurity-3.0.17/test/test-cases/regression` 按来源索引批量回放。每条
JSONL 记录保留解析后的原始用例及成功的原生观测，末尾给出总数。适配器不支持的形状标记
`unhandled`；规则拒绝、运行器错误和预期不符标记 `failure`。相对规则包含路径以源夹具目录
为工作目录解析。每条源记录仅计入 `observed`、`failures` 或 `unhandled` 之一，类别计数
之和等于 `cases`。`observed` 表示已实现断言匹配（包括匹配的解析拒绝正则），或没有请求
受支持断言；不表示全部预期字段均已验证。缺失证据记录在 `expected_assertions` 并归类为
`missing_assertion_evidence`，与适配器错误区分。断言不匹配（含错误日志正则）只算失败。
运行器、设置或输出故障属于适配器错误，已分类的原生规则加载拒绝除外；匹配的拒绝谓词算
已观测，缺失或不匹配的预期算失败。`categories` 为互斥计数。适配器未验证全部夹具语义，
不能据此证明兼容性。

每条用例记录包含连接身份：绝对路径 `source_root`、其下 POSIX `relative_path`、
文件内从零开始的 `ordinal`，以及精确源文件字节的 SHA-256。连接时使用全部四项；仅文件名
或旧展示字段 `source` 不唯一。`raw_case` 保留该用例预期。JSON 无效/不可读及根形状无效
属于文件级记录（不虚构用例序号）；子进程启动失败、超时、非零退出及 JSON 输出格式错误
属于用例级记录，并保留声明的用例。即使非零退出，只要 stdout 是结构有效的观测 JSON，也会保留观测、退出码和有界输出，并将整行标为失败；单项断言仅按可靠结构化证据判定。此举区分断言失败与传输不可用，不会把非零进程当作成功。无有效 JSON 时断言保持未评估。后续用例失败不影响此前记录。

适配器将请求及响应头、夹具中的响应状态码（缺省时才使用 200）及字符串数组正文分块传入原生公开 API。在请求头、（如有）请求正文、响应头和响应正文阶段后，记录每阶段返回码及结构化干预字段（是否存在/是否中断、状态码和 URL）。夹具的 `http_code` 与最后一次观测到的干预比较；没有干预时按 200 处理。阶段观测用于诊断。遇到不支持的数据形状或格式错误的运行器输出时明确失败。第一个回归记录是解析错误，因此使用 `action-block.json` 的第二条记录。

预期输出为 `HTTP 400 matches fixture expectation`，并附真实阶段轨迹。可运行 `python3 -m unittest verification/reference-regression/test_runner.py` 执行已知答案、区分性状态码不匹配及格式错误输入测试。这只是本地夹具执行工具，并未覆盖完整回归集；尚未规范化或断言所有可观察结果，也未断言完整日志、捕获值或集合。不会访问任何在线目标。

The adapter's source-indexed batch records classify failed replays as
`reference_load_rejection`, `http_assertion_mismatch`, or an adapter transaction,
runner, or unclassified error. A failed HTTP assertion retains actual stage
observations in its reason; a reference load rejection has no transaction
observations and is not treated as an engine mismatch. Re-run the same command
to retain a JSONL index of each source file and record ordinal. The earlier
780-case result (664 observed, 116 failures) is superseded; preserve it only as
a historical report, not current evidence. The same local corpus was replayed
after implementing byte-oriented regex predicates: 780 cases, 661 observed,
119 failures and 0 unhandled. Failures comprise 43 debug-log regex mismatches,
59 error/server-log regex mismatches, 9 parser-error regex mismatches and 8 HTTP
mismatches. Of observed rows, 15 retain unobservable non-HTTP assertion evidence
and 26 parser-error predicates matched. Raw JSONL artifact
`07a99dc7-1ffd-47c7-a9dd-4a67492e07c1` (SHA-256
`c5606a31da11e4659ce07c5289f5f63d14e16de07e030ecd7948a9471a95cf32`)
includes source records, raw base64 observations and each predicate outcome;
rerun the command above to reproduce. These counts are not pass claims. Audit logs remain unobservable
through this public API. A disruptive-rule control confirms that the server-log callback
produces no message for the deny rule, while the public transaction channel
reports its HTTP 418 intervention. The runner defaults to the upstream server-log callback and retains exact log
bytes in base64 fields (`server_log_raw_base64`, `debug_log_raw_base64`), distinct
from structured RuleMessage records. Set `MODSEC_REFERENCE_LOG_MODE=rule_message`
to exercise that mode. Expected error/debug regexes use a local C++ adapter
linked to system `libpcre2-8`, matching v3.0.17's `modsecurity::Utils::Regex`
PCRE2 8-bit flavor. The helper is compiled on first use with the system compiler
and pkg-config; it adds no project dependency and uses no unsafe code. Fixture
expressions are UTF-8 encoded; log bytes are never decoded. A `\\K` known answer
distinguishes PCRE2 from Python `re`. Empty regex is a
valid match; malformed regex is a distinct failure; empty log bytes are
available evidence and can mismatch. Audit predicates remain
`unavailable_evidence` because audit bytes are not exposed. Synthetic tests cover
positive, mismatch, malformed, non-UTF-8 and missing-evidence cases.
# Rust public-API replay (incremental)

`rust-replay` is a separate, line-oriented adapter that calls the production
`modsec` public API. Its hex-framed stdin accepts one independent case per line;
each output line is the corresponding load/phase-1 result, preserving input
order and preventing transaction state from leaking between cases. Build with
`cargo build --locked --manifest-path verification/reference-regression/rust-replay/Cargo.toml`
and run its existing controls with `cargo test --locked --manifest-path
verification/reference-regression/rust-replay/Cargo.toml`.

This increment is a transport/API smoke harness, not a complete CRS replay.
It does not claim support for fixture-supplied rules/configuration or fixture
assertions. The original regression inventory remains separately handled by
`run_batch.py`; do not treat unsupported/unavailable input as a pass.

### Rust public-Engine batch replay

`python3 verification/reference-regression/run_rust_batch.py /opt/modsecurity-3.0.17/test/test-cases/regression`
replays the unchanged local JSON regression records through the separate Rust
adapter. Every output line retains its source path/index and original record.
The adapter reports Rust load rejection distinctly from observed all-phase output;
neither is treated as a native-compatible assertion. Request-body and response
data are transported independently through the adapter and consumed in their
corresponding phases; fixture expectations remain preserved
in `original`. Run the command without piping/truncating output when
retaining the inventory. This report does not claim full fixture semantic
coverage.


### Replay fidelity and scope (Rust adapter)

The upstream v3.0.17 JSON regression runner is `test/regression/regression.cc` and `regression_test.cc`. It parses the `rules` JSON string array, concatenates its entries into one SecLang source (`update_rules_from_yajl_node`), loads a per-test rules object after loading `SecDebugLogLevel 9`, and skips disabled/resource-incompatible cases. It then provides client/server connection metadata, URI/method/version, request headers/body and response inputs through transaction phases. The Rust adapter currently does **not** reproduce that configuration or setup/skip logic: its `Engine.load` receives only the fixture's decoded `rules` entries joined with newline separators, then constructs a request from the available method/URI/headers and request-body
inputs alongside response and connection metadata. This conversion is necessary because fixture JSON contains an array, not a literal source file; source record bytes and SHA are retained, but these are not claimed to be identical to the SecLang bytes loaded. No absent setting is invented.

Rust observations include ordered public-API results for request headers/body, response headers/body, and logging. Successful observations cover these executed phases; phase errors and load rejections remain separately classified. Each fixture expectation is retained with an individual disposition. Only `expected.http_code` compared with the status of an observed deny is evaluated; all other assertions remain `not_evaluated` because the adapter has no verified mapping for them. Frame errors, load rejections, and stage execution errors have distinct typed protocol tags. Unsupported shapes are `unsupported_input`. The adapter does not reproduce enabled/version/resource gates or apply upstream `SecDebugLogLevel 9`. Response-field dispositions distinguish absent, unsupported, and supplied-to-engine data; supplied data is only described as consumed when replay reaches its phase, and this makes no claim that fixture assertions were evaluated. A previously retained 780-record report is historical evidence from the earlier phase-1-only adapter: it summarizes 639 load rejections, 139 phase-1 observations, and 2 stage errors (`replayed: 778`, `errors: 2`). These counts are not results of the current all-phase adapter and have not been recomputed. The two historical stage-error rows are ordinals 0 and 2 in `action-skip.json`, identified by record SHA-256 `72d986338d56e80908d4c50d39e6860fd75d52227b47dcdd890a9c22675be895` and `0d1bfa13b34e985406c575ffe30c4f86ab5c7eed1415bb6c215df5fff332743b`, respectively. Each has expected skip-diagnostic assertions and `http_code`, but those assertions remain `not_evaluated`; neither row was rerun or reclassified. This is replay coverage, not semantic assertion coverage.

### Rust replay fidelity boundary

The v3.0.17 JSON runner is in `test/regression/regression.cc` and
`regression_test.cc`. It decodes the fixture `rules` string array and appends
each element plus LF to SecLang source (`update_rules_from_yajl_node`). It
loads `SecDebugLogLevel 9` before each case and applies enabled/resource skip
gates, then supplies client/server metadata, URI/method/version, request
headers/body and response input over transaction stages. The Rust replay keeps
the source file SHA-256, each record's UTF-8 byte range and exact original JSON
record bytes. Separately it retains each decoded rule string and the exact
UTF-8 source bytes passed to `Engine::load` (each rule followed by LF); original
JSON bytes are not represented as SecLang. It also records the upstream
per-case config source `SecDebugLogLevel 9\n`, but does **not** apply it to the
Rust engine. It does not reproduce fixture skip gates or other configuration.
It executes request headers, request body, response headers, response body,
then logging in order. The request frame carries five optional connection/version
byte fields (client address/port, server address/port, HTTP version), followed
by an explicit request-body presence bit and bytes. Absent and supplied-empty
remain distinct. Its append-only response tail carries status, protocol,
ordered headers and body chunks. Each component's presence is independent;
`-1` preserves an absent status/collection and zero preserves an explicitly
empty collection. Omitted protocol remains absent. Request connection fields
and body reach the matching public `Request` builder methods. Response header/body variables are consumed by their corresponding
phases. The engine exposes a contiguous borrowed body, so chunk boundaries are
preserved on the wire but necessarily concatenated for engine consumption.
Observed effective status is taken from the last phase `Outcome` carrying an
intervention status, matching `regression.cc`'s per-stage `actions()` updates;
it is never taken from fixture expectations. These controls are local synthetic
tests, not corpus replays.
Per-case expected assertions are retained individually. Only `expected.http_code`
with a Rust `Outcome::Deny { status, .. }` is evaluated; that mapping records
expected and actual status and a matched/mismatched disposition. All other
assertions remain unevaluated; outcomes are not otherwise fixture matches or
semantic coverage.

Each expected assertion is emitted separately with its disposition, explicit
mapping, and provenance for the original JSON expectation and available public
Rust observation. No assertion key is silently treated as mapped to a similarly
named phase result. A non-object expectation is marked `not_comparable`. This is
not full assertion coverage or native-runner parity.

### Ordered stage evidence

For a load rejection the bridge records `attempted=load`, no completed engine
phases, every uncalled phase as skipped, and the load error reason. For a
stage error it records the attempted phase, successful earlier outcomes in
order (including deny/reject versus continue), the failed phase/reason, and
later phases explicitly skipped. Legacy or malformed diagnostics retain their
text but have unknown attempt/completion state; the adapter does not infer it.
Frame errors occur before loading and do not claim an Engine call. These
backwards-compatible fields are evidence, not fixture assertion results.
# Assertion comparison boundary

For the narrow observable mapping currently supported, a fixture `expected.http_code` is compared only when the Rust public API reports `Outcome::Deny { status, .. }`; the row records expected and actual status and `matched`/`mismatched`. `Continue` does not imply HTTP 200: the public API has not supplied a response status, so that assertion remains `not_evaluated`. Debug/audit-log assertions and all other unmapped fields remain not evaluated. This is not native-runner parity or full fixture execution.

Rows carry stable `root`, relative `path`, zero-based `ordinal`, and source-file SHA-256. Rust launcher/build failures retain one row per decodable inventory record, with expectations per key and an unevaluated disposition; file read/decode errors are reported separately because no trustworthy inventory/ordinal can be recovered. A late child lifecycle failure marks earlier rows unreliable while preserving their prior observation under `prior_evidence`; it does not convert missing output into a match. Tool coverage remains limited to request/response public Engine phases and the single verified deny-status mapping above. Build, launcher, malformed protocol, and child lifecycle failures are stage errors, not assertion results.

## Prepared-record comparison (reporting only)

### Rust outcome observation schema (narrow synthetic KAT)

The Rust replay producer emits ordered `stage=result` entries for each
successfully executed public phase. `continue` has no status or rule identity;
an absent stage is unavailable, not an implicit `continue`. Redirects are
encoded atomically as `redirect(status=N;rule_id=N;path_hex=...)`: the hex value
is the UTF-8 bytes of the literal path, independent of status and rule identity.
The producer KAT executes ordinary local synthetic fruit paths (`/fruit/pear`
and `/fruit/plum`) with the same status and rule id, and checks that the paths
remain different; paths are never followed. This establishes only this
producer/parser slice, not general replay compatibility, filesystem behavior,
fixture assertion coverage, or behavior for unobserved calls. Load and stage
errors remain errors with completed/skipped calls explicit; they are not
translated into successful observations. Historical results remain usable as
their original evidence, subject to their recorded scope and limitations.

### Rust 结果观测模式（受限合成 KAT）

Rust 回放生产器按顺序输出成功执行的公开阶段 `stage=result`。`continue` 不带状态码或规则
身份；缺失阶段表示不可用，绝不隐式视为 `continue`。重定向以原子形式编码为
`redirect(status=N;rule_id=N;path_hex=...)`：十六进制字段是字面路径的 UTF-8 字节，且与
状态码及规则身份分别保存。生产器 KAT 实际执行普通本地合成水果路径（`/fruit/pear` 与
`/fruit/plum`），使用相同状态码和规则 ID 并验证路径仍不同；不会跟随路径。此证据仅覆盖
该生产器/解析器切片，不证明一般回放兼容性、文件系统行为、夹具断言覆盖率或未观测调用的
行为。加载和阶段错误仍作为错误保留，并明确记录已完成/跳过调用，不会转换成成功观测。历史
结果仍可使用，但仅限其原始证据范围及已记录局限。

`run_rust_batch.py` exposes `compare_prepared_records` for synthetic prepared
records. Callers explicitly declare each field's stage, public/internal
classification and reliability. `status` uses the existing public phase
outcome status schema also used for `expected.http_code`. Both sides retain
source identity, assertion disposition, original observation and provenance.
Thus expected 201 paired with two reliable 202 observations remains two failed
assertions while the observed field is equal; 202 versus 203 differs. Missing
values are `not_comparable`, malformed statuses `invalid`, internal fields
`internal_only`, and unreliable evidence is not comparable. This additive
report compares no undeclared dimensions and makes no whole-case equivalence
claim; equal hashes or equal predicate outcomes never establish compatibility.
If the requested stage occurs more than once on either side, that field is
`not_comparable`; the report never selects one duplicate and discards the rest.

## 已准备记录比较（仅报告）

`run_rust_batch.py` 提供针对合成已准备记录的 `compare_prepared_records`。调用方须
明确声明字段阶段、公开/内部属性及可靠性。`status` 使用现有公开阶段结果状态结构，
也是 `expected.http_code` 的依据。输出保留两侧源身份、断言处置、原始观测和来源信息。
因此预期 201、两侧可靠观测均为 202 时，断言仍均失败，但观测字段相等；202 与 203
则不同。缺失值为 `not_comparable`，无效状态为 `invalid`，内部字段为
`internal_only`，不可靠证据不可比较。该附加报告不比较未声明维度，也不声称整个用例
等价；相同哈希或断言结果不代表兼容。
任一侧请求阶段出现多次时，该字段为 `not_comparable`；报告不会选择其中一项并丢弃其余观测。

## Explicit stage correspondence projection

`stage_projection.py` is a small reporting-only projection for prepared synthetic
records. `project_pair(native, rust, declaration, fields)` requires the declared
suite, revision, root, root-relative path, source hash, ordinal, base, stage and
transaction. Both records must independently match the declared source identity;
exactly one observation/actual stage must match declared stage and transaction.
It retains raw references, originals and per-side assertion outcomes separately
from actual-field comparisons. Invalid/missing values and unreliable or
unmatched stages cannot pass. It does not infer pairs from assertions or merge
host/intervention outcomes. Run KATs with
`python3 -m unittest verification/reference-regression/test_stage_projection.py`.
The initial closed actual-field schema accepts only `status` values `apple`,
`banana`, or `orange`; unknown fields and arbitrary same-type values are invalid,
not equal. Extend this schema only with an explicit field contract and KATs.
All labels are synthetic fruit names; this is not corpus replay.

## 显式阶段对应投影

`stage_projection.py` 是面向已准备合成记录的简易报告投影。
`project_pair(native, rust, declaration, fields)` 要求明确声明套件、版本、根目录、根目录相对路径、
源文件哈希、序号、基线、阶段和事务。两侧记录必须分别匹配声明的源身份，且观测/实际阶段必须恰好
有一项匹配声明的阶段与事务。输出分别保留原始引用、原始记录和两侧断言结果，并独立比较实际字段。
无效/缺失值以及不可靠或未匹配阶段不能成为通过；不会依据断言推断配对，也不会混合宿主/干预结果。
使用 `python3 -m unittest verification/reference-regression/test_stage_projection.py` 运行 KAT。
标签仅为合成水果名称，不是语料回放。

### Native `run_batch.py` ingress (v1)

`adapt_native_batch` accepts the real per-case `run_batch.py` envelope only when
an explicit `modsec-reference-run-batch/v1` manifest repeats and matches its
root, relative path, source digest and zero-based ordinal. The producer itself
has no schema tag; this adapter does not pretend otherwise. Its stage bindings
name the original stage-list index, source phase, projected stage and transaction.
Absent stages stay absent; child failures remain unreliable; the original
record and assertion are retained separately. No corpus or runner is invoked.

### Prepared Rust producer ingress (v1)

`adapt_rust_batch` in `stage_projection.py` accepts a `run_rust_batch.py` row
only with an explicit `modsec-rust-reference-run-batch/v1` manifest binding the
row's root, relative path, exact source-file digest and ordinal. Each stage
binding names the source list index and stage label, plus the projected stage
and transaction; no positional transaction or missing/skipped observation is
invented. Producer stage records and assertion dispositions remain intact.
Unobserved, mismatched bindings stay stage entries without actual values; row
disposition other than completed all-phase observations makes evidence
unreliable. This is reporting-only and tested on synthetic labels, not corpus
input.

Both ingress adapters now expose the explicitly bound measured stage list under
`actual.stages`, which is the section consumed by `project_pair`; `observation`
is retained as a reporting alias. The complete source row remains in `original`
and assertion results remain in `assertion`. A producer-to-projection KAT binds
the actual native `phase` and Rust `stage` shapes, then demonstrates two failed
assertions alongside a reliably different measured status. No fixture, corpus,
engine, or security case is executed by this test. Existing reports made with
the prior adapter output are not evidence that `project_pair` compared those
adapted Rust actuals: rerun only any report claiming this ingress-to-pair
composition; standalone projection/adaptation evidence is unaffected.

Rust producer assertion dispositions now keep every original predicate
`not_evaluated` after a `stage_execution_error` (including gated later phases);
partial earlier observations are retained as diagnostics, not treated as
completed assertions. This is distinct from a completed observation whose
assertion mismatches. Synthetic KAT: `python3 -m unittest
verification.reference-regression.test_rust_batch` (see
`AssertionDispositionTests`). This does not infer that the prerequisite
failure is environmental or an engine defect.

## Manifest-led paired report (bounded synthetic observations)

`inventory_report.py INVENTORY NATIVE.jsonl RUST.jsonl DECLARATIONS.json` emits a report without launching producers. Both batch producers emit versioned `producer_scope` envelopes. The report joins by exact relative path, source digest, and ordinal; retains duplicate declarations, missing rows, duplicates, and orphans; and validates producer source hashes and declared scope. Native runtime provenance additionally requires the measured runner executable and resolved `libmodsecurity` path/hash with pkg-config version 3.0.17. Rust provenance requires the checked-out crate manifest and the measured executable path/hash emitted by the batch invocation. Missing or mismatched runtime evidence withholds the paired conclusion. Load acceptance is separate from execution; equal rejection is explicitly not execution. Only accepted, uniquely identified, adequately bound rows reach `stage_projection`; ordinary status/intervention are compared independently from fixture assertions. Missing observations remain unavailable. Synthetic fruit fixtures are not corpus/compatibility evidence.

Synthetic controls: `python3 -m unittest verification.reference-regression.test_inventory_report verification.reference-regression.test_stage_projection`. They include end-to-end distinct same-basename paths, failed assertions with independent actuals, load acceptance/rejection/unavailable evidence, intervention/status, and a later sibling. Earlier reports based only on status lack load/intervention conclusions; existing assertions remain fixture verdicts, not actual execution equivalence. Broader batch controls are listed in `verification/gaps/T891-native-request-metadata.md`.


### 清单驱动配对报告（范围受限）

运行方式：`python3 verification/reference-regression/inventory_report.py INVENTORY NATIVE.jsonl RUST.jsonl DECLARATIONS.json`。工具不会启动生产器。它按完整相对路径、摘要和序号匹配并保留清单项、重复项、缺项、孤立行及断言。Native 运行身份要求实测 runner 与加载器解析出的 libmodsecurity 路径/摘要及 3.0.17 版本；Rust 要求 crate 清单和本次实际执行文件路径/摘要。缺失或不匹配时不作配对结论。加载接受与事务执行分开；相同拒绝不代表执行。只有唯一、身份完整且加载接受的行才比较 status/intervention。断言、缺失观测及可靠性独立保留。

合成测试：`python3 -m unittest verification/reference-regression.test_inventory_report verification/reference-regression.test_stage_projection`。覆盖同名不同路径、失败断言与不同实际值、状态缺失、加载接受/拒绝/不可用及后续兄弟项。未读取或运行语料，未改动生产器、引擎或依赖。

The stage projection KAT also invokes the locked local Rust batch producer on a fixed synthetic POST/GET fruit fixture. It explicitly binds each produced phase-1 result to its source identity and stage: typed `deny(status=418)` projects to 418, whereas `continue` has no manufactured status. Rejected loads and unavailable/launch-error rows remain unreliable. This is a producer/projection KAT, not a native producer comparison or general compatibility result.

### Native intervention-status evidence and current verification fault

`adapt_native_batch` treats a stage status as an HTTP status only when the producer explicitly marks intervention and the value is an exact Python integer (never `bool`) in the producer's inclusive 100–999 contract. Missing, null, non-integer, or out-of-range intervention status makes the native row unreliable; its original record and lifecycle ledger remain preserved, and sibling stage values remain visible but cannot be used to certify a pair. A non-intervention FFI return code of zero remains non-HTTP evidence and does not invalidate an otherwise complete row. Pair comparison applies the same 100–999 status range. This is synthetic KAT coverage, not corpus evidence. The open verification fault `VERIF-REF-REGRESSION-KAT-001` tracks the findings against [PR #606](https://github.com/ADD-SP/modsec/pull/606), including supplemental finding #6358310815. Independent review #6358216319 preceded the #606 merge; an additional request remained outstanding at merge; finding #6358310815 arrived afterward. No retroactive approval or closure is claimed.

A native row is reliable only when every explicit stage binding resolves to an existing stage object at the declared source index with the exact declared source-stage name. Missing, mismatched, or misordered bindings preserve the original record and placeholder/sibling projections, but mark the row unreliable so it cannot certify comparisons. Synthetic in-memory KATs cover these cases and a correctly bound control. This is projection-contract evidence only; it does not validate a producer or engine.

`adapt_rust_batch_strict` is the opt-in measured-row trust boundary: callers provide the source case independently, and exact occurrence equality plus the raw `observed\t` payload / decoded observation agreement is required. A detached or malformed/missing protocol observation is unreliable; expected assertions remain separate and never repair missing actuals. The legacy adapter continues to support hand-authored synthetic rows without claiming source attestation. Its fruit KAT is schema/projection-only; no official suite or compatibility credit is claimed.

`adapt_rust_batch_strict` 是实测行的显式信任边界：调用方独立提供源用例，必须精确匹配该出现位置，并核对原始 `observed\t` 负载与解码观测。脱离来源或协议观测缺失/格式错误时均标为不可靠；预期断言保持独立，不能补造实际结果。旧适配器仍可处理调用方编写的合成数据，但不声称来源已验证。水果用例仅验证模式/投影，不计官方套件或兼容性证据。

### Declaration-level channel ledger

`inventory_report.py` preserves every declared stage/transaction actual comparison independently from native and Rust fixture assertions. Each actual field reports `equal`/`different` when measured, `not_applicable` only when both bound observations explicitly mark it outside their observation domain, `unavailable` when a known mapped channel is absent, `unknown_mapping` for an unmapped requested field, `untrusted_binding` when declaration-to-position linkage fails, or `prerequisite_failure` when provenance/execution prerequisites fail. Missing values alone do not establish non-applicability. Assertions remain verbatim, separate evidence; they never substitute for measurements. A phase return is not an outcome, and a `Continue` result is not treated as HTTP 200. This reporting-only inventory is not a suite run or compatibility claim.

`inventory_report.py` emits `declaration_summary` from manifest test positions and
explicit pair stage bindings, independently of native/Rust output presence. Case,
stage, and expected-key denominators are separate; unresolved expectation schema
is explicit. Comparison totals count only measured `equal`/`different` actual
fields; paired declarations with missing or unbound observations remain outside
that count. Assertion totals count producer assertions, not fixture assertion
results. This is reporting over supplied synthetic/local artifacts, not execution,
and does not establish unlisted stages, keys, or compatibility.

The focused report KAT uses two synthetic fruit cases, two declared stages per
case, and two expectation keys per case. It checks empty, one-sided, and paired
observations, plus digest mismatch, duplicate/orphan rows, and unresolved
expectation schema; no missing observation is measured or passed. A generated
780-position ledger checks declaration arithmetic without reading fixtures or
running producers. These are schema/report checks only; this is not a general
denominator or compatibility claim.

`receipt_admission.py` is the canonical typed, in-memory admission boundary for
declaration positions and uniquely keyed native/Rust rows. It retains each
file/case position, occurrence, typed identity and declared fields (including
unknown values), and rejects wrong ordinal convention, duplicate identity,
missing/duplicate rows, malformed types, and missing, incomplete, or identity-mismatched declaration scope shape. A receipt
establishes identity linkage only: it does not prove dispatch, execution, or
attestation. Existing producer provenance, source digest, runtime and scope
checks remain mandatory before a paired comparison. KATs use synthetic fruit
labels only; no producer or engine is run.
Nested JSON objects and arrays are retained as distinct immutable typed
snapshots (including insertion/order, empty containers, repeated records, and
distinct scalar kinds); unsupported non-JSON Python values are rejected rather
than stringified or silently coerced. This fixes a lossy internal representation
at the admission boundary; it changes neither declaration counts nor assertion
policy and invalidates no prior producer measurements. Permanent synthetic KATs
exercise mutation-after-admission and typed readback.

Supplied Rust stage projections preserve explicitly measured `outcome`,
`host_effect`, `message_count`, ordinary message text, `logdata`, and ordered
`tags` when the producer row actually contains them. Absence stays absent;
these values are never reconstructed from expected assertions. `messages` is
retained as an explicitly supplied list only. This does not establish native
producer meanings or a cross-producer mapping for message fields; unsupported
comparisons remain unavailable. Typed action-result status extraction remains
limited to the documented action variants.

The data-only composition KAT sends hand-authored native and Rust batch rows
through their ordinary adapters and `project_pair`. It confirms Rust supplied
fields and repeated tag/message order survive normalization, while native
message semantics remain unavailable: the native adapter does not assert those
fields. Nested message entries are compared only when every present key has a
recognized shape (`message`/`logdata` text, `tags` string list); malformed
entries are invalid rather than equal. Missing or malformed values never become
empty values. These KATs do not establish producer semantics.
