# CRS regression adapter / CRS 回归适配器

This offline tool preserves each FTW YAML source and its parsed assertions in `MANIFEST` JSONL records on stderr; stdout from `convert TEST_DIR CRS_DIR` is exclusively v1 transport cases, one compact JSON value per declared test. `check` consumes JSONL objects `{ "expected": <manifest case>, "observed": <one-side raw result> }` and independently checks requested log IDs plus status/interception when supplied. Missing observations yield `pending`; `check` never compares implementations. The original source YAML is retained unmodified in the manifest. Files with no `tests` list produce a pending manifest record rather than silently disappearing.

The converter recursively visits `.yaml` and `.yml` files, preserving YAML mappings as ordered entry vectors before JSON projection. Header entries become ordered byte-pair arrays, retaining duplicate names and source order. Do not infer HTTP field normalization from this representation; fixture semantics belong to the host engine.

Accounting rerun against the installed tree: 336 YAML/YML files, 5,329 textual `test_id:` occurrences (one is not a scenario), 5,328 emitted transport cases, and 5,329 manifest records (5,328 scenario records plus one non-test document). Multiple YAML documents per file are processed. This establishes enumeration only, not complete fixture/assertion semantics; unsupported expectations remain pending and this is not ready for formal verification.

Source fields are projected into synthetic fixtures; exact FTW payload/file-reference and multiple request/response-phase semantics, and several output assertion dialects, are not implemented. Raw test and YAML are retained; unsupported or missing observations must remain pending. The checker has limited support for `expect_ids`/`no_expect_ids`; logs must expose each event `id` or `rule_id`. Other FTW log filters are not established as equivalent.

Fixture request projection recognizes `autocomplete_headers`: `false` preserves the explicit header set; `true` adds missing body `Content-Length` and `Content-Type` for structured `data`, without replacing supplied fields. Raw base64 `encoded_request` bytes are decoded and projected with duplicate header order intact. Invalid base64, malformed request lines, and conflicting structured fields yield a pending assertion with a reason; they never fall back to a synthetic GET. Missing versions default to `1.1`; explicit `HTTP/` is stripped only in transport projection. These rules are locally self-tested, not verified against FTW runtime behavior. No traffic is sent.

Rules embed the regression README DetectionOnly `SecAction` (phase 1, pass, rule-engine DetectionOnly, removal of 910000, PL4 and listed request limits), followed by absolute includes of `crs-setup.conf.example` and `rules/*.conf`. Host assumptions: CRS checkout at the supplied absolute directory; compatible Include/glob expansion and CRS config variable loading per regression README; fresh engine state per case and shared rules across ordered transactions; synthetic memory-only transaction fixtures, with no implicit Host header. No FTW, Docker, network, external targets or unsafe execution. The adapter does not establish host include/config equivalence.

The retired `serde_yaml` / `unsafe-libyaml` stack has been removed. YAML documents are consumed as yaml-rust2 parser events into an ordered syntax tree; aliases are expanded, unsupported tags and unresolved/recursive aliases are rejected, and mapping pairs are preserved before projection. `serde_json` is pinned to explicitly unaffected 1.0.28 and serde to 1.0.228. On 2026-12-13 UTC, every registry package in the committed lockfile was checked against the crates.io version API (`/api/v1/crates/{name}/{version}`); all were published more than 336 hours before inspection. The returned timestamps and calculated ages are recorded in `DEPENDENCY-AGE.md`. `cargo audit` reports no advisories, and `cargo deny check` passes advisories, bans, licenses and sources. The private, unpublished adapter alone is exempted from license declaration via `[licenses.private]`; third-party license checking remains enabled.

Run with `cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 >cases.jsonl 2>manifest.jsonl`; do not mix stderr into the case stream. Run `cargo test` and `cargo clippy --all-targets -- -D warnings` from this directory. This is a partial adapter; it is not ready for formal §5.2 verification.

## 中文

此离线工具在 stderr 的 `MANIFEST` JSONL 中保留每个 FTW YAML 原文及解析断言；`convert TEST_DIR CRS_DIR` 的 stdout 仅输出 v1 传输用例，每个声明测试一行紧凑 JSON。`check` 接收 `{ "expected": <manifest case>, "observed": <单侧原始结果> }` JSONL，并独立检查请求的日志 ID，以及提供时的状态码/拦截结果。缺少观测时返回 `pending`；`check` 不比较实现。YAML 原文未经修改地保存在 manifest。缺少 `tests` 列表的文档产生 pending manifest 记录，不会静默丢弃。

请求投影识别 `autocomplete_headers`：`false` 保留显式 header 集；`true` 对结构化 `data` 添加缺失的 body `Content-Length` 与 `Content-Type`，不覆盖已提供字段。原始 base64 `encoded_request` 按字节解码，保留重复 header 顺序。无效 base64、畸形 request line 和互相冲突的结构化字段均使断言标为 pending 并给出原因，绝不回退为合成 GET。缺失版本默认 `1.1`；显式 `HTTP/` 仅在传输投影时移除。以上规则仅经本地自测，未与 FTW 运行时核对；不会发送任何流量。

转换器递归读取 `.yaml` 和 `.yml`，在 JSON 投影前以有序条目向量保存 YAML 映射；header 转换为有序字节对数组，保留重复名称及来源顺序。重新核算：336 个 YAML/YML 文件、5,329 个 `test_id:` 文本出现（其中一处不是场景）、5,328 个传输用例、5,329 条 manifest（5,328 条场景记录及一条非测试文档）。支持每文件多个 YAML 文档。这仅证明枚举完整，不代表夹具/断言语义完整；不支持的预期仍为 pending，当前不适用于正式验证。FTW payload/文件引用、多请求/响应阶段及若干断言语义尚未实现；原始内容保留。checker 仅有限支持 `expect_ids`/`no_expect_ids`。

规则文本包含回归 README 的 DetectionOnly `SecAction`，随后为 CRS setup/rules 绝对路径 Include。宿主须提供 `/opt/owasp-crs-4.31.0`，支持兼容的 include/glob 解析及配置解析，并在隔离的内存合成 fixture 中进程内执行。不得使用 FTW、Docker、网络、外部目标或不安全执行。转换器不独立验证生产引擎的 include 语义。

运行命令：`cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 >cases.jsonl 2>manifest.jsonl`；不要将 stderr 混入 case 流。此适配器仍不完整，不能用于正式 §5.2 验证。

已移除废弃的 `serde_yaml` / `unsafe-libyaml` 依赖。YAML 由 yaml-rust2 事件流解析为有序语法树；别名展开，显式拒绝不支持标签及未解析/递归别名，并在投影前保留映射序列。`serde_json` 固定为明确不受影响的 1.0.28，serde 为 1.0.228。正式宣称依赖合规前，仍须完成 audit、deny 和逐 crate 发布时间核验。
