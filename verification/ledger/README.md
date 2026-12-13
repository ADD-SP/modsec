# Case ledger / 用例台账

## English

`cargo run -- ledger` reads newline-delimited JSON envelopes and emits one JSON report. Without the argument, it canonicalizes v1 case records one per line. stderr is reserved for diagnostics; malformed input exits nonzero.

Envelope schema: `{"case": CASE, "generator":"name/version", "seed":123, "shard":"0/8", "input_ref":"artifact://raw", "verdicts":[{"tool":"tool/version","applicable":true,"compared":true,"complete":true,"outcome":"match","input_ref":"artifact://input","output_ref":"artifact://output"}]}`. Each tool may occur once per envelope; shown fields are required. Outcomes are opaque external imports, never calculated here. Identity canonicalization ignores top-level id, equates byte-string/byte-array encodings, fills transaction defaults and preserves ordering. Duplicate cases across generators/seeds/shards count once. Eligibility requires at least one explicit applicable+compared+complete verdict. Provenance links are retained; differing eligible outcomes are reported.

**Scale limitation:** cases and provenance are currently indexed in memory. Not demonstrated for 100M; external-sort/disk-backed indexing and capacity tests remain required. This tool includes no engine transport or verdict logic.

## 中文

`cargo run -- ledger` 读取逐行 JSON 信封并输出一份 JSON 报告。不带参数时逐行规范化 v1 用例。标准错误仅用于诊断；输入无效时非零退出。

信封格式：`{"case": CASE, "generator":"名称/版本", "seed":123, "shard":"0/8", "input_ref":"artifact://原始输入", "verdicts":[{"tool":"工具/版本","applicable":true,"compared":true,"complete":true,"outcome":"match","input_ref":"artifact://输入","output_ref":"artifact://输出"}]}`。每个信封中的工具不得重复，所示字段必填。结果是不透明的外部导入值，本工具不计算判定。身份规范化忽略顶层 id、统一字节字符串与字节数组、补齐事务默认值并保持顺序。跨生成器/种子/分片的重复用例只计一次。至少一个结果明确标记适用、已比较且完整才计入有效数。保留来源链接并报告有效结果间的不同结论。

**规模限制：** 当前用例和来源记录保存在内存中，尚未证明可处理 1 亿规模；仍需外部排序/磁盘索引及容量测试。本工具不含引擎传输和判定逻辑。
