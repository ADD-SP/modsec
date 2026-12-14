# CRS regression adapter / CRS 回归适配器

This offline tool preserves each FTW YAML source and its parsed assertions in `MANIFEST` JSONL records on stderr; stdout from `convert TEST_DIR CRS_DIR` is exclusively v1 transport cases, one compact JSON value per declared test. `check` consumes JSONL objects `{ "expected": <manifest case>, "observed": <one-side raw result> }` and independently checks requested log IDs plus status/interception when supplied. Missing observations yield `pending`; `check` never compares implementations. The original source YAML is retained unmodified in the manifest. Files with no `tests` list produce a pending manifest record rather than silently disappearing.

The converter recursively visits `.yaml` and `.yml` files, preserving YAML mappings as ordered entry vectors before JSON projection. Header entries become ordered byte-pair arrays, retaining duplicate names and source order. Each scenario manifest has a separate `auxiliary_metadata` sidecar indexed by stable case/stage ID. It retains every raw input field (including `uri` and `version`), decoded `encoded_request` octets as base64, and mapping provenance. Wire octets map to v1 `T` byte fields without byte rewriting; this does not prove FTW host semantics. Do not infer HTTP field normalization from this representation; fixture semantics belong to the host engine.

Accounting rerun against the installed tree: 336 YAML/YML files, 5,328 transport scenarios, 5,329 manifest records (5,328 scenario records plus one non-test/empty-file record), and 5,334 projected transactions/stages. Multiple YAML documents per file are processed. `python3 census.py cases.jsonl manifest.jsonl` asserts scenario accounting and per-case transaction-to-stage projection and reports exhaustive assertion key/type counts; see `ASSERTION-CENSUS.md`. The census records 5,313 log containers: 4,176 `expect_ids`, 1,088 `no_expect_ids`, 12 `match_regex`, and 38 `no_match_regex`. The checker also evaluates `msg`, `data`, `severity`, `accuracy`, `ver`, `rev`, `maturity`, and `tags` against individual structured log events. This establishes enumeration and implemented checker behavior, not complete fixture/FTW runtime semantics; unsupported expectations remain pending and this is not ready for formal verification.

The converter emits one transaction per declared FTW stage, in stage order, as one lossless scenario group. Input transaction `stage_id` is `<case-id>#<zero-based-stage>:input`; output `assertion_id` is the corresponding `:output` identity. Checker reports retain both IDs and source order. Observations must carry the matching stage ID; missing, extra, reordered, or mismatched stage observations cannot pass. For `retry_once`, a failed first attempt requires a `retry` transaction with the same `stage_id`; absent retry evidence is pending, and a supplied retry with wrong identity is pending. Each output assertion retains raw output. Malformed stage inputs remain materialized with explicit pending reasons. This is a transport projection, not an emulation of FTW's runner: stage-to-stage behaviors such as `follow_redirect`, real HTTP dispatch, FTW log markers, and output assertion semantics are not thereby established. `check` supports observed event IDs (`expect_ids`/`no_expect_ids`), metadata fields on individual nested log events (`msg`, `data`, `severity`, `accuracy`, `ver`, `rev`, `maturity`, `tags`), explicit raw `log_text` regexes, status/interception, error evidence and retry evidence; missing evidence is pending. Unsupported assertion keys remain pending. These limits mean this is not ready for formal verification.

### `data` values are literals, not paths

The census's 959 `data` and four `encoded_request` values containing `/` or `\\` are string-content candidates, not resolved file references. Go-FTW v2.3.0 is pinned to tag commit [`7dfb95a878ab6eb74707315fe744e7bedaa1dcc1`](https://github.com/coreruleset/go-ftw/tree/7dfb95a878ab6eb74707315fe744e7bedaa1dcc1). Its [`test/data.go`](https://github.com/coreruleset/go-ftw/blob/7dfb95a878ab6eb74707315fe744e7bedaa1dcc1/test/data.go#L15-L31) returns `data` after template evaluation, otherwise base64-decodes `encoded_data`; neither branch opens a path. [`test/files.go`](https://github.com/coreruleset/go-ftw/blob/7dfb95a878ab6eb74707315fe744e7bedaa1dcc1/test/files.go#L31-L59) opens only the YAML test file selected by the glob. The runner obtains request data from `testInput` and calls `getRequestFromTest` ([`runner/run.go` lines 134-181](https://github.com/coreruleset/go-ftw/blob/7dfb95a878ab6eb74707315fe744e7bedaa1dcc1/runner/run.go#L134-L181)); no payload path resolution is performed there. The checked-in [`TestEncodedRequest.yaml`](https://github.com/coreruleset/go-ftw/blob/7dfb95a878ab6eb74707315fe744e7bedaa1dcc1/runner/testdata/TestEncodedRequest.yaml#L9-L16) contains a base64-encoded complete HTTP request. Source SHA-256: `test/data.go` `b3a4157213c072671050bdc1f2cd0321043b92cba1581e74b77498e6996a865e`; `test/files.go` `aab94803882ca652fad0a24d229cca9eab4ea75cf3bb1d8d03ac3e5abee67e5e`; `runner/run.go` `db205a15e809a3a9457d572b21c83f1eb8c49450bdb11f37b23f324f568701b3`; encoded-request test `73abcfbe99ea652662a0f36937e81a101ab2f39a40069f5bd70c5f71630581db`.

Accordingly, slash/backslash in corpus payload text (including file-looking strings) must be preserved as wire data, never opened or resolved. This conclusion is about Go-FTW's pinned source path, not proof the adapter matches every runtime behavior. Go-template evaluation/Sprig functions are not implemented and remain pending where encountered. The distinct `encoded_data` field is base64-decoded locally into body bytes; invalid or non-string values remain pending. `encoded_request` is also decoded and projected locally. Neither implementation establishes template/runtime or parser/host equivalence.

Example local workflow (no external request is sent):

```sh
cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 >cases.jsonl 2>manifest.jsonl
python3 census.py cases.jsonl manifest.jsonl
printf '%s\n' '{"expected": {"assertions": [{"raw_output": {"status": 403}}]}, "observed": {"status": 403}}' | cargo run -- check
```
`check` input is one JSON object per line; its output is one report per line. Use the generated manifest case as `expected` in real checks. A `pending` result means evidence/semantics are unavailable, not a pass.

Go-FTW v2.3.0 `test/defaults.go` verifies method `GET`, URI `/`, version `HTTP/1.1`, protocol `http`, destination `localhost`, and port `80`; its `postProcessAutocompleteHeaders` defaults autocomplete to true, with `stop_magic` inverted and explicit `autocomplete_headers` taking precedence. Projection now uses those defaults (the transport version token is `1.1`) and adds missing body `Content-Length`/`Content-Type` for structured nonempty data when autocomplete applies. Raw `encoded_request` continues to select the raw-request path. Source SHA-256: `test/defaults.go` `8c98fb1fb9d7cf93a1ae796da4953540c52d463b9cb3594567d82c106838beb9`; `test/types.go` `2ab301e4da818ce1e6f5b4eaf0fcbee9c633b9817a53d5e49a63ea69c80f1e7a`; `runner/run.go` `db205a15e809a3a9457d572b21c83f1eb8c49450bdb11f37b23f324f568701b3`. Inputs not modeled here remain pending: config overrides, source/client fields, template/Sprig evaluation, malformed-template behavior, stop-magic/header postprocessing details beyond this projection, follow-redirect, HTTP client/server behavior and FTW logging/assertions. `encoded_data` is decoded as described below, but Go template evaluation and full runtime behavior remain unverified. This is source research plus local memory-only tests, not runtime parity evidence; no corpus payload was fetched/executed and no target traffic was sent.

Rules embed the regression README DetectionOnly `SecAction` (phase 1, pass, rule-engine DetectionOnly, removal of 910000, PL4 and listed request limits), followed by absolute includes of `crs-setup.conf.example` and `rules/*.conf`. Host assumptions: CRS checkout at the supplied absolute directory; compatible Include/glob expansion and CRS config variable loading per regression README; fresh engine state per case and shared rules across ordered transactions; synthetic memory-only transaction fixtures, with no implicit Host header. No FTW, Docker, network, external targets or unsafe execution. The adapter does not establish host include/config equivalence.

The retired `serde_yaml` / `unsafe-libyaml` stack has been removed. YAML documents are consumed as yaml-rust2 parser events into an ordered syntax tree; aliases are expanded, unsupported tags and unresolved/recursive aliases are rejected, and mapping pairs are preserved before projection. `serde_json` is pinned to explicitly unaffected 1.0.28 and serde to 1.0.228. On 2026-12-13 UTC, every registry package in the committed lockfile was checked against the crates.io version API (`/api/v1/crates/{name}/{version}`); all were published more than 336 hours before inspection. The returned timestamps and calculated ages are recorded in `DEPENDENCY-AGE.md`. `cargo audit` reports no advisories, and `cargo deny check` passes advisories, bans, licenses and sources. The private, unpublished adapter alone is exempted from license declaration via `[licenses.private]`; third-party license checking remains enabled.

Run with `cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 >cases.jsonl 2>manifest.jsonl`; do not mix stderr into the case stream. Run `cargo test` and `cargo clippy --all-targets -- -D warnings` from this directory. This is a partial adapter; it is not ready for formal §5.2 verification.

## 中文

### `data` 是字面值而非路径

语料 payload 中的斜杠和反斜杠（包括看似文件名的字符串）必须作为 wire 数据保留，不能打开或解析为路径。此结论只针对固定版本 Go-FTW 的源码路径，不证明适配器匹配所有运行时行为。`data` 的 Go 模板/Sprig 求值尚未实现，遇到时仍须 pending。独立字段 `encoded_data` 已在本地解码为请求体字节；无效或非字符串值仍为 pending。`encoded_request` 也在本地解码投影。两者都不证明模板/运行时或 parser/host 等价。

此离线工具在 stderr 的 `MANIFEST` JSONL 中保留每个 FTW YAML 原文及解析断言；`convert TEST_DIR CRS_DIR` 的 stdout 仅输出 v1 传输用例，每个声明测试一行紧凑 JSON。`check` 接收 `{ "expected": <manifest case>, "observed": <单侧原始结果> }` JSONL，并独立检查请求的日志 ID，以及提供时的状态码/拦截结果。缺少观测时返回 `pending`；`check` 不比较实现。YAML 原文未经修改地保存在 manifest。缺少 `tests` 列表的文档产生 pending manifest 记录，不会静默丢弃。

Go-FTW v2.3.0 的 `test/defaults.go` 源码证实 method `GET`、URI `/`、version `HTTP/1.1`、protocol `http`、destination `localhost`、port `80` 默认值；`postProcessAutocompleteHeaders` 默认开启自动补 header，`stop_magic` 取反，显式 `autocomplete_headers` 优先。投影已采用这些默认值（传输版本 token 为 `1.1`），结构化非空 body 在自动补 header 时添加缺失的 `Content-Length` / `Content-Type`。`encoded_request` 仍走原始请求分支。来源 SHA-256：`test/defaults.go` `8c98fb1fb9d7cf93a1ae796da4953540c52d463b9cb3594567d82c106838beb9`；`test/types.go` `2ab301e4da818ce1e6f5b4eaf0fcbee9c633b9817a53d5e49a63ea69c80f1e7a`；`runner/run.go` `db205a15e809a3a9457d572b21c83f1eb8c49450bdb11f37b23f324f568701b3`。未建模且必须 pending：配置覆盖、source/client 字段、模板/Sprig 求值、模板错误行为、此投影未覆盖的 stop-magic/header 后处理细节、follow-redirect、HTTP 客户端/服务端行为及 FTW 日志/断言。`encoded_data` 已按下文所述解码为请求体字节，但模板求值及完整运行时行为仍未验证。此处为源码研究和本地内存测试，不是运行时等价证据；未获取/执行任何语料 payload，也未向目标发流量。

转换器递归读取 `.yaml` 和 `.yml`，在 JSON 投影前以有序条目向量保存 YAML 映射；header 转换为有序字节对数组，保留重复名称及来源顺序。重新核算：336 个 YAML/YML 文件、5,329 个 `test_id:` 文本出现（其中一处不是场景）、5,328 个传输用例、5,329 条 manifest（5,328 条场景记录及一条非测试文档）和 5,334 个投影事务/阶段。支持每文件多个 YAML 文档。语料含 5,313 个 log 容器：4,176 个 `expect_ids`、1,088 个 `no_expect_ids`、12 个 `match_regex`、38 个 `no_match_regex`。Checker 可对单个嵌套结构化事件检查 `msg`、`data`、`severity`、`accuracy`、`ver`、`rev`、`maturity`、`tags`。此结果证明枚举及已实现 checker 行为，不代表夹具/FTW 运行时语义完整；不支持的预期仍为 pending，当前不适用于正式验证。转换器将每个声明 stage 按原顺序作为一个无损场景组输出。每项输出断言保留原始 output、稳定的 case/stage 标识及源顺序；`check` 按该顺序关联观测，并报告预期阶段数与观测事务数。事务缺失或多余都不能使场景组通过。格式错误的阶段输入仍会保留并附带明确 pending 原因。这只是传输投影，并非 FTW runner 模拟；它不确立 `follow_redirect`、真实 HTTP 分发、FTW 日志标记或输出断言语义。checker 支持日志 ID、上述结构化 metadata、显式 raw log regex、状态/拦截、错误及重试观测；regex 需原始格式化日志文本，缺失证据仍为 pending。

Go-FTW v2.3.0 固定于提交 `7dfb95a878ab6eb74707315fe744e7bedaa1dcc1`。其 `test/data.go` 第 15-31 行将 `data` 当模板文本并解码 `encoded_data`，不会打开路径；`test/files.go` 第 31-59 行只打开 glob 选中的 YAML 测试文件；`runner/run.go` 第 134-181 行取得输入并构造请求。故 census 中 959 个含斜杠的 `data` 和 4 个 `encoded_request` 是内容候选，不是待解析路径，形似文件名的字符串也必须作为数据保留。来源 SHA-256 及链接见英文节。该结论不等于证明适配器完整复刻 Go-FTW：模板/Sprig 求值及 FTW 多阶段运行器语义仍属待完成项；`encoded_data` 已在本地解码为请求体字节，但 Go-FTW 模板/运行时等价性仍未验证。遇到未支持语义必须 pending，不能当作通过。

示例：`cargo run -- convert TEST_DIR CRS_DIR >cases.jsonl 2>manifest.jsonl`，再运行 `python3 census.py cases.jsonl manifest.jsonl`；逐条检查时将生成的 manifest case 与单侧 observation 包成 `{"expected": ..., "observed": ...}` 输入 `cargo run -- check`。缺失观测产生 pending；不发送外部流量。

规则文本包含回归 README 的 DetectionOnly `SecAction`，随后为 CRS setup/rules 绝对路径 Include。宿主须提供 `/opt/owasp-crs-4.31.0`，支持兼容的 include/glob 解析及配置解析，并在隔离的内存合成 fixture 中进程内执行。不得使用 FTW、Docker、网络、外部目标或不安全执行。转换器不独立验证生产引擎的 include 语义。

运行命令：`cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 >cases.jsonl 2>manifest.jsonl`；不要将 stderr 混入 case 流。此适配器仍不完整，不能用于正式 §5.2 验证。

已移除废弃的 `serde_yaml` / `unsafe-libyaml` 依赖。YAML 由 yaml-rust2 事件流解析为有序语法树；别名展开，显式拒绝不支持标签及未解析/递归别名，并在投影前保留映射序列。`serde_json` 固定为明确不受影响的 1.0.28，serde 为 1.0.228。2026-12-13 UTC 核对锁文件中每个 registry crate 的 crates.io 发布时间，均超过 336 小时；时间戳和计算年龄见 `DEPENDENCY-AGE.md`。`cargo audit` 未报告 advisory，`cargo deny check` 通过 advisory、bans、license 和 source 检查。私有未发布的适配器仅自身豁免 license 声明，第三方许可证检查仍启用。

## Stage-planning corpus limits

See `ASSERTION-CENSUS.md` for the current offline measurement: 5,334 stages,
2,962 `data` bodies, 11 encoded requests, 19 explicit autocomplete settings,
and five retry assertions. The projection does not establish Go-FTW runtime
semantics. Config overrides and client/source address/port remain unmodeled;
unsupported or unobserved assertions must remain pending. The
local corpus has no `encoded_data` or `follow_redirect` keys; absence is not a
compatibility result.

`encoded_data` and `encoded_request` use Go-compatible base64 semantics: CR and
LF are ignored, while other invalid whitespace and malformed padding remain
errors. Every decoded octet is preserved. Invalid
or non-string encoded fields remain visible in the raw input and mark the stage
projection `pending`; they are never treated as an empty successful body.

### Historical formatting findings

The historical verifier identified rustfmt differences in `verification/crs/src/main.rs` at the 56bace8 and d352d6e revisions (reported around lines 361 and 313, respectively). The current source includes those changes and `cargo +nightly fmt --all -- --check` passes on the updated head; running `cargo +nightly fmt --all` produces no source diff. Thus the exact resolution is canonical rustfmt formatting of the accumulated source, not a deferred check. Historical local test and Clippy results remain evidence only for their stated revisions; this does not claim formal differential verification.

### 历史格式检查发现

历史验证者指出 56bace8 和 d352d6e 的 `verification/crs/src/main.rs` 有 rustfmt 差异（分别约在报告的 361、313 行）。当前源码已包含这些变更；更新后的 head 上 `cargo +nightly fmt --all -- --check` 通过，执行 `cargo +nightly fmt --all` 不产生源码差异。因此问题已由累计源码的标准 rustfmt 格式解决，并非延期检查。历史本地测试与 Clippy 结果仅适用于各自记录的提交；此处不声称通过正式差分验证。

### Retry result fields and accounting

For each assertion, `primary_field_results` records checks against the original transaction and preserves first-attempt provenance. `field_results` is the effective set: it equals the primary checks unless a failed primary attempt has a supplied retry with the same expected `stage_id`, in which case it contains the retry checks. Overall assertion status uses that effective attempt. A failed retry remains failed; missing retry evidence or a retry identity mismatch is pending. `retry_once` is a requested fallback expectation, not evidence that FTW actually retried.

Scenario accounting is separate from assertion results. It reports expected/observed primary transaction counts, missing/surplus counts, unmatched stage IDs, duplicate expected identities, duplicate primary observations, duplicate retry IDs, and surplus retries. Retries are not additional primary stages. A primary count mismatch makes accounting pending; duplicate expected identities, observations, or retry IDs and surplus retries also make accounting pending. A stage-identity mismatch is reported as unmatched and makes the affected assertion pending, even if the count is complete. This adapter's passing results and corpus counts earn no credit toward formal compatibility or required differential/random validation thresholds; they establish only the explicitly implemented checks and accounting, not runtime parity.
