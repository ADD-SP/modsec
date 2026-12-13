# Case ledger / 用例台账

## English

`cargo run -- ledger` reads newline-delimited JSON envelopes and emits one JSON report. Without the argument, it canonicalizes v1 case records one per line. stderr is reserved for diagnostics; malformed input exits nonzero.

Envelope schema: `{"case": CASE, "generator":"name/version", "seed":123, "shard":"0/8", "input_ref":"artifact://raw", "verdicts":[{"tool":"tool/version","applicable":true,"compared":true,"complete":true,"outcome":"match","input_ref":"artifact://input","output_ref":"artifact://output"}]}`. Each tool may occur once per envelope; shown fields are required. Outcomes are opaque external imports, never calculated here. Identity canonicalization ignores top-level id, equates byte-string/byte-array encodings, fills transaction defaults and preserves ordering. Duplicate cases across generators/seeds/shards count once. Eligibility requires at least one explicit applicable+compared+complete verdict. Provenance links are retained; differing eligible outcomes are reported.

Ledger uses external sort and streams provenance/mismatch JSONL records; memory is bounded by one canonical input and its distinct tool outcomes. Output lines have `type` values `provenance`, `mismatch`, and final `summary`; do not treat the run as complete without the summary line and successful exit. External-sort temporary disk remains proportional to input size. Tool verdicts must be unique per tool per envelope; repeated tool checks across envelopes are deduplicated, while conflicting complete outcomes fail closed.

## 中文

`cargo run -- ledger` 读取逐行 JSON 信封并输出一份 JSON 报告。不带参数时逐行规范化 v1 用例。标准错误仅用于诊断；输入无效时非零退出。

信封格式：`{"case": CASE, "generator":"名称/版本", "seed":123, "shard":"0/8", "input_ref":"artifact://原始输入", "verdicts":[{"tool":"工具/版本","applicable":true,"compared":true,"complete":true,"outcome":"match","input_ref":"artifact://输入","output_ref":"artifact://输出"}]}`。每个信封中的工具不得重复，所示字段必填。结果是不透明的外部导入值，本工具不计算判定。身份规范化忽略顶层 id、统一字节字符串与字节数组、补齐事务默认值并保持顺序。跨生成器/种子/分片的重复用例只计一次。至少一个结果明确标记适用、已比较且完整才计入有效数。保留来源链接并报告有效结果间的不同结论。

台账使用外部排序并流式输出 provenance/mismatch JSONL 记录；内存仅随单个规范输入及其不同工具结果增长。输出行的 `type` 为 `provenance`、`mismatch`，最后为 `summary`；只有成功退出且存在 summary 行才表示完整。外部排序临时磁盘仍与输入规模成正比。每个信封中每个工具的结果必须唯一；跨信封重复检查会去重，完整结果冲突时失败关闭。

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
