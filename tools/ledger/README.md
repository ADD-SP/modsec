# M1 batch provenance ledger / M1 批次来源账本

## English

This standard-library Python 3 tool merges the published `bootstrap-1` M1 streams described by the Quartz and Cedar READMEs. It is transport/index infrastructure only: it does not parse SecLang, run either engine, judge validity, or claim any generated record is effective verification credit. It neither assumes emitted means effective nor discards malformed input.

Identity is SHA-256 over a canonical encoding of profile (`bootstrap-1`), wire version (`M1`), exact decoded complete rule bytes, and the ordered transaction method-byte list. Thus transaction order and multiplicity matter. Diagnostic fields are not in the input contract and cannot affect identity. Each occurrence, including exact duplicates, retains its source label and one-based record ordinal. Malformed lines are retained verbatim as `raw_hex` with an explicit fault and receive no identity. Inputs are streamed line by line; SQLite stores the ledger. Export order is ingestion ID order; shard assignment is stable for a chosen shard count (`first 64 identity bits modulo shard count`). The first ingest persists the shard count; all later ingests, including after reopening, must use that same positive count. Conflicts are rejected before records are ingested. Nonempty legacy databases without this metadata are rejected because the modulus cannot be inferred safely. Malformed rows have no shard, so shard-filtered exports omit them; full exports retain their raw bytes and fault explanation.

```sh
python3 -m unittest discover -s tools/ledger/tests -v
python3 tools/ledger/ledger.py ingest /tmp/m1.sqlite quartz/run-1 batch.m1
python3 tools/ledger/ledger.py ingest /tmp/m1.sqlite cedar/run-1 other.m1
python3 tools/ledger/ledger.py export /tmp/m1.sqlite /tmp/ledger.jsonl
python3 tools/ledger/ledger.py export /tmp/m1.sqlite /tmp/shard-0.jsonl --shard 0
```

Each input source label must identify its origin (generator and batch/seed). Do not re-ingest the same label: `(source, ordinal)` is a unique occurrence key. Counts are transport bookkeeping only. M1 has no profile/version header, so this tool explicitly binds records to the merged README profile and M1 contract; future profile formats require separate identity versioning. Only use the published harmless synthetic method fixture profile; no external requests.

## 中文

本标准库 Python 3 工具合并 Quartz 与 Cedar README 所述的已发布 `bootstrap-1` M1 数据流。它仅提供传输与索引基础设施：不解析 SecLang、不运行任一引擎、不判断有效性，也不声称生成记录可计入验证数量。它不假设生成即有效，也不丢弃格式错误的输入。

身份由以下内容的规范编码经 SHA-256 得出：配置（`bootstrap-1`）、线格式版本（`M1`）、完整规则字节的精确解码值，以及有序事务方法字节列表。因此事务顺序和重复次数都会影响身份。输入约定不包含诊断字段，诊断字段不能影响身份。每次出现均保留来源标签及从 1 开始的记录序号，包括完全重复记录。格式错误的行以 `raw_hex` 原样保留并记录明确故障，不分配身份。输入逐行流式读取，账本存入 SQLite。导出按摄取 ID 排序；分片在指定分片数下稳定（身份前 64 位对分片数取模）。首次摄取会持久化分片数；之后每次摄取（包括重新打开数据库后）都必须使用相同的正数，冲突会在写入记录前拒绝。缺少该元数据的非空旧数据库会被拒绝，因为无法安全推断分片模数。格式错误的记录没有分片，因此分片筛选导出会省略它们；完整导出会保留原始字节和故障说明。

```sh
python3 -m unittest discover -s tools/ledger/tests -v
python3 tools/ledger/ledger.py ingest /tmp/m1.sqlite quartz/run-1 batch.m1
python3 tools/ledger/ledger.py ingest /tmp/m1.sqlite cedar/run-1 other.m1
python3 tools/ledger/ledger.py export /tmp/m1.sqlite /tmp/ledger.jsonl
python3 tools/ledger/ledger.py export /tmp/m1.sqlite /tmp/shard-0.jsonl --shard 0
```

每个来源标签须能识别其来源（生成器与批次/种子）。不要重复摄取同一标签：`(source, ordinal)` 是唯一出现记录键。数量仅为传输记账。M1 本身没有配置/版本头，因此工具明确绑定已发布 README 配置和 M1 约定；未来格式须单独版本化身份。仅使用已发布的无害合成方法夹具配置；不发送外部请求。
