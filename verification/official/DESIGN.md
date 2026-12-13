# Official fixture adapter design / 官方测试夹具适配器设计

## Scope / 范围

This crate supplies byte-preserving case-v1 serialization and a paired observation/assertion model. It does not decide whether two engines agree. The fixture source remains authoritative: IDs, raw JSON, original expected values, and harness interpretation must be retained in separate metadata. 本 crate 提供保真 case-v1 序列化及成对观测/断言模型，不判定两引擎是否兼容。夹具源是权威数据：标识、原始 JSON、原始预期及测试框架解释须另存元数据。

## Harness findings / 测试框架发现

The v3.0.17 unit harness reads JSON arrays in `test/test-cases/unit`; `UnitTest::from_yajl_node` in `test/unit/unit_test.cc` loads `type`, `name`, `input`, `param`, `ret`, `capture`, `resource`, `libinjection_override`, and `output`, and applies `json2bin` specifically to input/output (`\\xHH` and `\\uHHHH`). Assertions include component-specific return/output and sometimes capture/internal state. These must not be silently mapped to HTTP transactions; internal-only checks are unassessable externally. Raw component invocation requires a dedicated Rust-side bridge for each component, separate from case-v1.

Regression cases are parsed by `RegressionTest::from_yajl_node` in `test/regression/regression_test.cc`, with fields defined in `regression_test.h`. Header collections are vectors of pairs, so duplicate header names and order are meaningful and must be retained. The regression runner evaluates enabled/resource gates, rules, HTTP fields, status/redirect and audit/debug/error/parser expectations. Local fixture references and configuration must be materialized in an isolated working directory; remote resources are not fetched. Any assertion tied solely to reference-internal state is explicitly unassessable, not passed.

The current crate is the format/model foundation, not yet a complete JSON ingestion or native-component invocation adapter. This limitation is explicit; do not claim full official suite coverage until ingestion, source identity/expected-value preservation, assertion mapping and raw component runners exist.

## Interoperability / 互操作

`case_v1` emits one ASCII-compatible tab-separated line without trailing newline; callers append LF per stream record. Rules and every HTTP byte field use lowercase hex with `-` only for empty fields. Metadata must be persisted separately and never enter the case line. `/opt/modsecurity-3.0.17` source inspected locally; no external access or formal suite run performed.
