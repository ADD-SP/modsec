# Native reference transaction probe

`run_fixture.py` uses Python's standard-library JSON decoder on an unmodified
ModSecurity regression fixture and sends a length-delimited-by-line hex frame
through stdin to the C++ public-API runner. Hex framing preserves arbitrary
UTF-8 byte sequences (including tabs/newlines) without shell interpolation.
The runner loads the record's actual rules and executes its request locally;
there is no listener or network traffic.

The adapter frames the request as method, URI, and HTTP version (`1.1`); the native call follows `processURI(uri, method, version)`. This order is checked with compiled public-API predicates for POST versus GET and the protocol version. The upstream v3.0.17 implementation confirms that signature and stores the second argument as `REQUEST_METHOD`. The adapter passes request and response headers, the fixture response status (default 200 only when absent), and string-array body chunks to
the native public API. It records the return code and intervention (presence,
status, and URL) after request headers, request body when supplied, response
headers, and response body. Fixture `http_code` is compared with the last
observed intervention (or 200 when none occurred); stage observations are
printed for diagnosis. Unsupported shapes and malformed runner output fail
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

## 中文说明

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
The adapter reports Rust load rejection distinctly from observed phase-1 output;
neither is treated as a native-compatible assertion. Request-body JSON chunk strings are concatenated without separators as exact UTF-8 bytes (matching upstream `yajl_array_to_str`) and supplied to `Request`; absent and present-empty bodies have distinct frame markers, but the current public-engine observations do not distinguish these two inputs. Response inputs and fixture expectations remain unconsumed. Run the command without piping/truncating output when
retaining the inventory. This report does not claim full fixture semantic
coverage.


### Replay fidelity and scope (Rust adapter)

The upstream v3.0.17 JSON regression runner is `test/regression/regression.cc` and `regression_test.cc`. It parses the `rules` JSON string array, concatenates its entries into one SecLang source (`update_rules_from_yajl_node`), loads a per-test rules object after loading `SecDebugLogLevel 9`, and skips disabled/resource-incompatible cases. It then provides client/server connection metadata, URI/method/version, request headers/body and response inputs through transaction phases. The Rust adapter currently does **not** reproduce that configuration or setup/skip logic: its `Engine.load` receives only the fixture's decoded `rules` entries joined with newline separators, then creates a narrow method/URI/headers/body request. Body chunks are concatenated without separators and attached as bytes; each decoded chunk is truncated at its first NUL to mirror upstream `stringstream << YAJL_GET_STRING`. Original JSON chunks remain retained separately; public `Request` does not retain chunk boundaries. Absent body remains absent, while a supplied empty array is a present empty byte slice. Unsupported body shapes remain `unsupported_input`. This conversion is necessary because fixture JSON contains an array, not a literal source file; source record bytes and SHA are retained, but these are not claimed to be identical to the SecLang bytes loaded. No absent setting is invented.

Rust observations include ordered public-API results for request headers, request body, response headers, response body, and logging. Each fixture expectation is retained with an individual disposition. Only `expected.http_code` compared with the status of an observed deny is evaluated; all other assertions remain unevaluated because the adapter has no verified mapping for them. Frame errors, load rejections, and stage execution errors have distinct typed protocol tags; they are not all reported as Rust rule rejection. Unsupported request/rules shapes are `unsupported_input`. Response inputs, connection metadata, enabled/version/resource gates, and upstream `SecDebugLogLevel 9` application remain unavailable; request bodies are consumed as combined bytes. On the unchanged local 780-record inventory, 166 rows produced phase observations, 581 load rejections, and 33 stage execution errors (`replayed: 747`, `unsupported: 0`). Stage failures are retained as `stage_execution_error`, distinct from frame/adapter failures and not counted as successful replays. Among 774 supplied request-body arrays, 329 combine to nonempty bytes and 214 have multiple chunks; 445 combine to empty bytes. These are input counts, not compatibility claims. Actual outcome and per-assertion disposition are distinct. This is replay coverage, not semantic assertion coverage. The JSONL evidence is retained separately; reproduce with the command above.

Rust observations include ordered public-API results for request headers, request body, response headers, response body, and logging. Each fixture expectation is retained with an individual disposition. Only `expected.http_code` compared with the status of an observed deny is evaluated; all other assertions remain unevaluated because the adapter has no verified mapping for them. Frame errors, load rejections, and stage execution errors have distinct typed protocol tags; they are not all reported as Rust rule rejection. Unsupported request/rules shapes are `unsupported_input`. Response inputs, enabled/version/resource gates, and the upstream `SecDebugLogLevel 9` application remain unavailable; request bodies are consumed as combined bytes and connection metadata is supported only as described below. A previously retained 780-record report summarizes 639 load rejections, 139 phase-1 observations, and 2 stage errors (`replayed: 778`, `errors: 2`). The 139 phase-1 observations reconcile with the earlier aggregate of 134 acceptance plus 5 rejection observations. The two stage-error rows are ordinals 0 and 2 in `action-skip.json`, identified by record SHA-256 `72d986338d56e80908d4c50d39e6860fd75d52227b47dcdd890a9c22675be895` and `0d1bfa13b34e985406c575ffe30c4f86ab5c7eed1415bb6c215df5fff332743b`, respectively. Each has an expected skip-diagnostic assertion (rule IDs 2 and 3, respectively) and `http_code`; each assertion disposition is `not_evaluated`. Both observations have category `stage_execution_error`. No diagnostic payload, raw source fields, or report handles are included in this public summary. Neither row was rerun or reclassified. Actual outcome and per-assertion disposition are distinct. This is replay coverage, not semantic assertion coverage.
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
It executes only the supported method/URI/request-header phase-1 subset.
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

### Connection metadata extension

The Rust batch frame now carries optional client `ip`/`port`, server
`ip`/`port`, and `request.http_version` to `Request` via the public
`Engine` transaction API. Optional values are encoded as `-` (absent) or `+`
followed by hexadecimal UTF-8 bytes (present, including empty); numeric-looking
values remain strings, so ports such as `00443` and versions such as `1.10`
are not normalized. The adapter does not fill defaults. Tests exercise actual
Engine predicates with documentation-only addresses and absent version. JSON integer and fractional numeric tokens are parsed as their original token text (for example `11` and `1.10`), not via Python numeric normalization; the field disposition reports them as consumed protocol bytes. JSON booleans are not numbers for this adapter and are rejected as unsupported rather than reported consumed. Source inspection of the unmodified v3.0.17 `test/regression/regression_test.cc` confirms client/server fields are `ip` and `port`, and `request.http_version` is assigned from `YAJL_GET_NUMBER`; `regression.cc` passes all four connection values and the version to transaction setup. This documents the upstream accessor call, not unverified YAJL defaulting or malformed-value behavior.
Upstream connection objects with other shapes/field names are preserved in the
record but marked unsupported by the frame; response/configuration behavior,
skip gates and non-mapped assertions remain out of scope. This is harness
conformance, not a claim that all 780 original records were replayed or that
their assertions passed.
# Assertion comparison boundary

For the narrow observable mapping currently supported, a fixture `expected.http_code` is compared only when the Rust public API reports `Outcome::Deny { status, .. }`; the row records expected and actual status and `matched`/`mismatched`. `Continue` does not imply HTTP 200: the public API has not supplied a response status, so that assertion remains `not_evaluated`. Debug/audit-log assertions and all other unmapped fields remain not evaluated. This is not native-runner parity or full fixture execution.
