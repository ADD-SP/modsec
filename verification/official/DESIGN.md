# Official fixture adapter design / 官方测试夹具适配器设计

## Scope / 范围

This crate supplies byte-preserving case-v1 serialization and a paired observation/assertion model. It does not decide whether two engines agree. The fixture source remains authoritative: IDs, raw JSON, original expected values, and harness interpretation must be retained in separate metadata. 本 crate 提供保真 case-v1 序列化及成对观测/断言模型，不判定两引擎是否兼容。夹具源是权威数据：标识、原始 JSON、原始预期及测试框架解释须另存元数据。

## Harness findings / 测试框架发现

The v3.0.17 unit harness reads JSON arrays in `test/test-cases/unit`; `UnitTest::from_yajl_node` in `test/unit/unit_test.cc` loads `type`, `name`, `input`, `param`, `ret`, `capture`, `resource`, `libinjection_override`, and `output`, and applies `json2bin` specifically to input/output (`\\xHH` and `\\uHHHH`). Assertions include component-specific return/output and sometimes capture/internal state. These must not be silently mapped to HTTP transactions; internal-only checks are unassessable externally. Raw component invocation requires a dedicated Rust-side bridge for each component, separate from case-v1.

Regression cases are parsed by `RegressionTest::from_yajl_node` in `test/regression/regression_test.cc`, with fields defined in `regression_test.h`. Header collections are vectors of pairs, so duplicate header names and order are meaningful and must be retained. The regression runner evaluates enabled/resource gates, rules, HTTP fields, status/redirect and audit/debug/error/parser expectations. Local fixture references and configuration must be materialized in an isolated working directory; remote resources are not fetched. Any assertion tied solely to reference-internal state is explicitly unassessable, not passed.

The adapter ingests the complete Automake make-check inventory and records native unit invocations and paired observations; regression behavior requiring unsupported external/internal observations remains explicitly unassessable.

## Interoperability / 互操作

`case_v1` emits one ASCII-compatible tab-separated line without trailing newline; callers append LF per stream record. Rules and every HTTP byte field use lowercase hex with `-` only for empty fields. Metadata must be persisted separately and never enter the case line. `/opt/modsecurity-3.0.17` source inspected locally; no external access or formal suite run performed.

## Batch ingestion / 批量导入

`tools/ingest.py /opt/modsecurity-3.0.17 --out OUT` uses only Python's standard library and local source files. It emits regression HTTP transactions as LF-terminated `cases.case-v1` and one metadata JSON object per original fixture case. The metadata stores the fixture path, index, identifier, complete source file bytes and raw parsed case bytes as hex, original expectation, and assessment. Unit cases remain explicitly unassessable for case-v1 because they invoke native components; the adapter does not invent an HTTP interpretation. JSON objects are parsed as ordered pair sequences, retaining duplicate header keys. No remote fixtures are downloaded and no official tests are executed.

`tools/ingest.py` 使用 Python 标准库读取本地源码；回归 HTTP 事务写入以 LF 结尾的 `cases.case-v1`，每个原始用例另存一条元数据。元数据保留夹具路径、索引、标识、完整源文件及原始用例字节（hex）、原始预期和评估状态。单元用例调用原生组件，因此明确标记为不适用于 case-v1，不伪造 HTTP 输入。JSON 对象按有序键值对解析，保留重复请求/响应头。不会下载远程夹具，也不会运行官方测试。

## Full make-check inventory and native unit batch / 完整 make-check 清单与原生单元批次

The ingest walk reads the JSON paths listed by the checked-in `test/test-suite.in`, which `Makefile.am` includes as the Automake `TESTS` inventory. This is deliberately broader than `test/test-cases/{unit,regression}`. On the installed v3.0.17 tree it preserved 5,123 individual source cases (array members, not files); 777 regression members map to HTTP fixture records and the remaining 4,346 are raw component tests from unit and SecLang operator/transformation fixtures. Every native case gets a `native_invocation` record with decoded input/output bytes (matching `UnitTest::json2bin`), component type/name, parameter, capture, resource requirement and original expected return/output. The official `unit_tests` harness is the batch executor: it takes a fixture path and dispatches each loaded `UnitTest` by `type` to the unchanged `OperatorTest` or `TransformationTest` path in `test/unit/unit.cc`. The adapter does not build a shadow implementation of these native component APIs or modify the official harness.

`join_results.py metadata.jsonl reference.jsonl candidate.jsonl --out paired.jsonl` joins on exact fixture-relative path plus source array index. Input observations are JSONL records with that key and native `ret`/`output_hex` values or regression `assertions`. It evaluates the fixture's original expected values independently for both implementations; a missing side or unsupported assertion is unassessable, never a pass. This adapter does not assert reference/candidate equivalence. Resource-dependent and internal-only assertions remain explicitly qualified in metadata; results are observations only and do not constitute a formal suite run.
