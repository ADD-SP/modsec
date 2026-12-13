# Case ledger / 用例台账

## English

`cargo run -- ledger` reads newline-delimited JSON envelopes and emits one JSON report. Without the argument, it canonicalizes v1 case records one per line. stderr is reserved for diagnostics; malformed input exits nonzero.

Envelope schema: `{"case": CASE, "generator":"name/version", "generator_params":{}, "seed":123, "shard":"0/8", "input_ref":"artifact://raw", "verdicts":[{"tool":"tool/version","applicable":true,"compared":true,"complete":true,"outcome":"match","input_ref":"artifact://input","output_ref":"artifact://output"}]}`. `generator_params` must be an object; each tool may occur once per envelope; shown fields are required. Outcomes are opaque external imports, never calculated here. Identity canonicalization ignores top-level id, equates byte-string/byte-array encodings, fills transaction defaults and preserves ordering. Duplicate cases across generators/seeds/shards count once. Eligibility requires explicit applicable+compared+complete verdicts from at least two distinct tool names. Provenance links and generator parameters are retained; differing eligible outcomes are reported.

Ledger uses external sort and streams provenance/mismatch JSONL records; memory is bounded by one canonical input and its distinct tool outcomes. Output lines have `type` values `provenance`, `mismatch`, and final `summary`; do not treat the run as complete without the summary line and successful exit. External-sort temporary disk remains proportional to input size. Tool verdicts must be unique per tool per envelope; repeated tool checks across envelopes are deduplicated, while conflicting complete outcomes fail closed.

### Verified vectors and scale check

The unit vectors establish: (1) `id` changes and equivalent UTF-8-string/u8-array byte encodings have equal identity; (2) transaction order, repeated headers, and body chunk boundaries are identity-significant; (3) invalid bytes, unknown transaction fields, and negative integer fields reject; (4) one complete tool verdict is not eligible; (5) a matching complete result from each of two distinct tool names counts exactly once; and (6) two differing complete outcomes count once and produce a mismatch record. Incomplete, inapplicable, and un-compared verdicts are not added to the per-case outcome set.

Reproduction: `cargo test` in this directory. A synthetic batch of 100,000 envelopes for one identical case (16 shard labels, 100,000 distinct seeds and artifact references, `generator_params:{}`, two complete matching tools per record) completed with `distinct_inputs=1`, `eligible_distinct_inputs=1`, `mismatch_count=0`; output had 100,000 provenance rows and one summary. It took about 26 seconds in the development container on the rerun. A subsequent run of the built executable monitored `/proc/<pid>/status` every 10ms and observed peak `VmHWM` of 2,964 kB. These measurements demonstrate deduplication and streaming at 100k, not a 100-million performance guarantee. The fixture was generated as JSONL with Python `json.dumps(..., separators=(',', ':'))` and processed with `cargo run --quiet -- ledger < fixture.jsonl`.

Coverage snapshot (`cargo-llvm-cov` 0.9.2, `cargo llvm-cov --workspace --summary-only`): 85.11% line coverage across the CLI source. Unit and subprocess integration tests cover canonicalization, accounting, retry deduplication, mismatch output, and malformed imports; broader sort-failure and IO fault-path coverage remains outstanding.

## 中文

`cargo run -- ledger` 读取逐行 JSON 信封并输出一份 JSON 报告。不带参数时逐行规范化 v1 用例。标准错误仅用于诊断；输入无效时非零退出。

信封格式：`{"case": CASE, "generator":"名称/版本", "generator_params":{}, "seed":123, "shard":"0/8", "input_ref":"artifact://原始输入", "verdicts":[{"tool":"工具/版本","applicable":true,"compared":true,"complete":true,"outcome":"match","input_ref":"artifact://输入","output_ref":"artifact://输出"}]}`。`generator_params` 必须是对象；每个信封中的工具不得重复，所示字段必填。结果是不透明的外部导入值，本工具不计算判定。身份规范化忽略顶层 id、统一字节字符串与字节数组、补齐事务默认值并保持顺序。跨生成器/种子/分片的重复用例只计一次。至少两个不同工具名均有明确标记为适用、已比较且完整的结果，才计入有效数。保留来源链接和生成器参数，并报告有效结果间的不同结论。

台账使用外部排序并流式输出 provenance/mismatch JSONL 记录；内存仅随单个规范输入及其不同工具结果增长。输出行的 `type` 为 `provenance`、`mismatch`，最后为 `summary`；只有成功退出且存在 summary 行才表示完整。外部排序临时磁盘仍与输入规模成正比。每个信封中每个工具的结果必须唯一；跨信封重复检查会去重，完整结果冲突时失败关闭。

### 已验证向量与规模检查

单元测试向量验证：(1) 改变 `id` 和使用等价的 UTF-8 字符串/u8 数组编码不改变身份；(2) 事务顺序、重复头部和请求体分块边界属于身份；(3) 非法字节、未知事务字段和负整数会被拒绝；(4) 仅一个完整工具结果不具备有效资格；(5) 两个不同工具各有匹配的完整结果时只计一次；(6) 两个完整结果不同时只计一次并生成 mismatch 记录。不完整、不适用或未比较的结果不会进入每用例结果集合。

复现：在此目录执行 `cargo test`。对一个相同用例生成 100,000 个合成信封（16 个分片标签、100,000 个不同种子和工件引用、`generator_params:{}`、每条含两个匹配的完整工具结果），结果为 `distinct_inputs=1`、`eligible_distinct_inputs=1`、`mismatch_count=0`；输出包含 100,000 条来源记录及一条汇总，开发容器复跑耗时约 26 秒。随后运行已构建程序，并每 10 毫秒读取 `/proc/<pid>/status`，观测到峰值 `VmHWM` 为 2,964 kB。这些数据展示 100k 规模去重与流式处理，不代表 1 亿规模性能保证。夹具以 Python `json.dumps(..., separators=(',', ':'))` 生成 JSONL，并通过 `cargo run --quiet -- ledger < fixture.jsonl` 处理。

覆盖率快照（`cargo-llvm-cov` 0.9.2，`cargo llvm-cov --workspace --summary-only`）：CLI 源码行覆盖率 85.11%。单元与子进程集成测试覆盖规范化、计数、重试去重、差异输出及无效导入；排序失败和 IO 故障路径仍待更广泛覆盖。

### Dependency policy evidence / 依赖策略证据

The lockfile pins `serde_json` 1.0.28 (chosen because newer versions are within the 14-day embargo), with `serde` 1.0.228. On 2026-12-13 UTC, each registry version below was checked against its `pubtime` field from the crates.io sparse index (`https://index.crates.io/`); all are older than 336 hours:

| Crate | Locked version | crates.io pubtime (UTC) |
|---|---:|---|
| itoa | 0.4.8 | 2021-08-22T05:23:32Z |
| proc-macro2 | 1.0.107 | 2026-07-19T00:18:25Z |
| quote | 1.0.47 | 2026-07-19T00:16:57Z |
| ryu | 0.2.8 | 2019-05-02T00:29:22Z |
| serde | 1.0.228 | 2025-09-27T16:51:35Z |
| serde_core | 1.0.228 | 2025-09-27T16:51:25Z |
| serde_derive | 1.0.228 | 2025-09-27T16:51:16Z |
| serde_json | 1.0.28 | 2018-09-19T05:03:12Z |
| syn | 2.0.119 | 2026-07-15T00:23:48Z |
| unicode-ident | 1.0.27 | 2026-10-12T04:20:27Z |

`cargo audit` reported advisories ok; `cargo deny check` reported advisories, bans, licenses, and sources ok. The private unpublished package has no asserted owner license; `licenses.private.ignore` is scoped to it. Third-party crate license checks remain active. Commands run from this directory. Re-check dates when changing the lockfile.

中文：锁文件固定 `serde_json` 1.0.28（较新版本处于 14 天禁入期）和 `serde` 1.0.228。于 2026-12-13 UTC 按 crates.io 稀疏索引中的 `pubtime` 核对表内全部锁定版本，均早于 336 小时。`cargo audit` 的 advisories 检查通过；`cargo deny check` 的 advisories、bans、licenses、sources 检查通过。私有且不可发布的本项目不擅自声明所有者许可证；`licenses.private.ignore` 仅作用于本项目，第三方许可证检查仍启用。锁文件变化时必须重新核查。
