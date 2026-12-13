# CRS regression adapter / CRS 回归适配器

This offline tool preserves each FTW YAML source and its parsed assertions in `MANIFEST` JSONL records on stderr; stdout from `convert TEST_DIR CRS_DIR` is exclusively v1 transport cases, one compact JSON value per declared test. `check` consumes JSONL objects `{ "expected": <manifest case>, "observed": <one-side raw result> }` and independently checks requested log IDs plus status/interception when supplied. Missing observations yield `pending`; `check` never compares implementations. The original source YAML is retained unmodified in the manifest. Files with no `tests` list produce a pending manifest record rather than silently disappearing.

The converter recursively visits `.yaml` and `.yml` files, preserving YAML mappings as ordered entry vectors before JSON projection. Header entries become ordered byte-pair arrays, retaining duplicate names and source order. Do not infer HTTP field normalization from this representation; fixture semantics belong to the host engine.

**Known accounting blocker:** grep reports 5,291 textual `test_id:` occurrences in the installed tree, but the converter currently emits only 399 cases and 399 case-manifest lines. Complete accounting against the stated 5,328 official scenarios is not established. Resolve the discrepancy before claiming suite coverage; do not discard or count unrepresented scenarios as passing.

Source fields are projected into synthetic fixtures; exact FTW payload/file-reference and multiple request/response-phase semantics, and several output assertion dialects, are not implemented. Raw test and YAML are retained; unsupported or missing observations must remain pending. The checker has limited support for `expect_ids`/`no_expect_ids`; logs must expose each event `id` or `rule_id`. Other FTW log filters are not established as equivalent.

Rules embed the regression README DetectionOnly `SecAction` (phase 1, pass, rule-engine DetectionOnly, removal of 910000, PL4 and listed request limits), followed by absolute includes of `crs-setup.conf.example` and `rules/*.conf`. Host assumptions: CRS checkout at the supplied absolute directory; compatible Include/glob expansion and CRS config variable loading per regression README; fresh engine state per case and shared rules across ordered transactions; synthetic memory-only transaction fixtures, with no implicit Host header. No FTW, Docker, network, external targets or unsafe execution. The adapter does not establish host include/config equivalence.

Dependency-policy blocker: Cargo.lock contains deprecated `serde_yaml 0.9.34+deprecated` and `serde_json 1.0.157`; the required per-version index.crates.io publication-age audit has not been recorded. Build success is not dependency compliance.

Run with `cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 >cases.jsonl 2>manifest.jsonl`; do not mix stderr into the case stream. Run `cargo test` and `cargo clippy --all-targets -- -D warnings` from this directory. This is a partial adapter; it is not ready for formal §5.2 verification.

## 中文

此离线工具在 stderr 的 `MANIFEST` JSONL 中保留每个 FTW YAML 原文及解析断言；`convert TEST_DIR CRS_DIR` 的 stdout 仅输出 v1 传输用例，每个声明测试一行紧凑 JSON。`check` 接收 `{ "expected": <manifest case>, "observed": <单侧原始结果> }` JSONL，并独立检查请求的日志 ID，以及提供时的状态码/拦截结果。缺少观测时返回 `pending`；`check` 不比较实现。YAML 原文未经修改地保存在 manifest。缺少 `tests` 列表的文档产生 pending manifest 记录，不会静默丢弃。

转换器递归读取 `.yaml` 和 `.yml`，在 JSON 投影前以有序条目向量保存 YAML 映射；header 转换为有序字节对数组，保留重复名称及来源顺序。当前核算阻塞：安装树中 grep 统计 5,291 个 `test_id:` 文本出现，但转换器只输出 399 个 case 和 399 条 case manifest；未证明覆盖所称的 5,328 个官方场景。必须查明差异，不能把未表示的场景算作通过。FTW payload/文件引用、多请求/响应阶段及若干断言形式语义尚未实现；保留原始测试和 YAML，不支持/缺少观测时须为 pending。checker 仅有限支持 `expect_ids`/`no_expect_ids`。

规则文本包含回归 README 的 DetectionOnly `SecAction`，随后为 CRS setup/rules 绝对路径 Include。宿主须提供 `/opt/owasp-crs-4.31.0`，支持兼容的 include/glob 解析及配置解析，并在隔离的内存合成 fixture 中进程内执行。不得使用 FTW、Docker、网络、外部目标或不安全执行。转换器不独立验证生产引擎的 include 语义。

运行命令：`cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 >cases.jsonl 2>manifest.jsonl`；不要将 stderr 混入 case 流。此适配器仍不完整，不能用于正式 §5.2 验证。
